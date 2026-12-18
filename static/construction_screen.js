/* The construction screen: where the civilian factories work at one focus's date, one card per
 * project, in three tabs after the Construction page's tables (industry, state, province).
 *
 * `construction.js` makes it once, handing it the plan's construction `model`. Every edit made
 * here is written on the screen's focus, through `model.set` and friends, which call
 * `ctx.edited`; the redraw that follows comes back through `render`. Adding a project picks a
 * building from the list drawn in the dialog (`#cons-list`), in the state chosen above it.
 */

window.Planner.constructionScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#cons-screen");
  var projectsEl = $("#cs-projects");
  var listEl = $("#cons-list");
  var pickerEl = $("#cs-picker");
  var stateSelect = $("#cs-state");

  var tabs = [];
  dialog.querySelectorAll(".ps-tab").forEach(function (button) { tabs.push(button.dataset.tab); });

  var focusId = null;
  var tab = tabs[0] || "";
  var picking = false;

  function tabOf(building) { return tabs.indexOf(building.group) === -1 ? tabs[0] : building.group; }

  /* --- drawing ----------------------------------------------------------- */

  /* The factories as the game draws them: one slot each, as many as a project can take, each
     holding the count clicking it sets. */
  function grid(n) {
    var icon = '<svg viewBox="0 0 16 16"><use href="#cs-factory"/></svg>';
    var html = "";
    for (var i = 0; i < model.maxFactories; i++) {
      html += '<span class="g' + (i < n ? "" : " off") + '" data-n="' + (i + 1) + '" title="' +
        esc(model.factoriesText(i + 1)) + '">' + icon + "</span>";
    }
    return '<div class="ps-grid civil" aria-hidden="true">' + html + "</div>";
  }

  function stateOptions(chosen) {
    return model.stateOrder.map(function (id) {
      var state = model.states[id];
      return '<option value="' + esc(id) + '"' + (id === chosen ? " selected" : "") + ">" +
        esc(state.name) + "</option>";
    }).join("") +
      (model.states[chosen] ? "" : '<option value="' + esc(chosen) + '" selected>' + esc(chosen) + "</option>");
  }

  /* What a state holds at the start: its category, infrastructure, slots and factories. */
  function stateFacts(state) {
    return '<span title="Catégorie">' + esc(state.category || "—") + "</span>" +
      "<span>infrastructure " + state.infrastructure + "</span>" +
      "<span>" + state.slots + " emplacements</span>" +
      '<span title="Usines civiles, militaires et chantiers navals au départ">' +
      state.civilian + " civ. · " + state.military + " mil. · " + state.dockyards + " nav.</span>";
  }

  function badge(entry) {
    var now = entry.now, was = entry.before;
    if (!entry.here) return "";
    if (!was) return '<span class="badge new">nouvelle</span>';
    var parts = [];
    if (was.state !== now.state) parts.push(model.stateOf(was.state).name + " → " + model.stateOf(now.state).name);
    if (was.levels !== now.levels) parts.push("×" + was.levels + " → ×" + now.levels);
    if (was.factories !== now.factories) parts.push(was.factories + " → " + now.factories);
    return '<span class="badge">' + esc(parts.join(" · ")) + "</span>";
  }

  function stepper(act, value, max, title) {
    return '<div class="ps-count" title="' + esc(title) + '">' +
      '<button data-act="' + act + '-minus" title="Moins (Maj : 5)">−</button>' +
      '<input type="number" class="ps-n" data-field="' + act + '" min="1" max="' + max + '" value="' + value + '">' +
      '<button data-act="' + act + '-plus" title="Plus (Maj : 5)">+</button></div>';
  }

  /* One project: a bar with its building, what this focus changes, its levels, factories and
     actions, then its picture, its state and the factories' grid. */
  function card(entry) {
    var now = entry.now;
    var building = model.buildingOf(now.building);
    var state = model.stateOf(now.state);
    var action = entry.born === focusId
      ? '<button data-act="remove" title="Supprimer cette construction">✕</button>'
      : (entry.here ? '<button data-act="undo" title="Annuler la modification faite à cette date">↺</button>' : "") +
        '<button data-act="stop" title="Arrêter cette construction à cette date">⏹</button>';
    return '<div class="ps-card civil' + (entry.here ? " here" : "") + '" data-project="' + esc(now.project) + '">' +
      '<div class="ps-top">' +
      '<span class="cs-grip" draggable="true" title="Glisser pour réordonner">⠿</span>' +
      '<span class="nm" title="' + esc(building.name) + '">' + esc(building.name) + "</span>" +
      badge(entry) +
      '<span class="grow"></span>' +
      '<span class="cs-label">nombre max</span>' +
      stepper("levels", now.levels, model.maxLevels(building), "Nombre maximum à construire") +
      '<span class="cs-label">usines</span>' +
      stepper("factories", now.factories, model.maxFactories, model.factoriesText(now.factories)) +
      '<div class="ps-actions">' + action + "</div></div>" +
      '<div class="ps-bottom">' +
      '<div class="ps-item">' +
      '<span class="ps-type">' + esc(building.group || "Construction") + "</span>" +
      (building.icon ? '<img src="' + esc(building.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      (building.cost ? '<span class="ps-cost">coût ' + esc(building.cost) + "</span>" : "") +
      "</div>" +
      '<div class="cs-state"><select data-act="state" title="État où construire">' + stateOptions(now.state) +
      "</select>" + stateFacts(state) + "</div>" +
      grid(now.factories) +
      "</div></div>";
  }

  function stoppedCard(entry) {
    var building = model.buildingOf(entry.before.building);
    return '<div class="ps-card civil stopped" data-project="' + esc(entry.now.project) + '">' +
      '<div class="ps-top"><span class="nm">' + esc(building.name) + "</span>" +
      '<span class="badge">arrêtée ici · ' + esc(model.stateOf(entry.before.state).name) + " · " +
      esc(model.factoriesText(entry.before.factories)) +
      '</span><span class="grow"></span>' +
      '<div class="ps-actions"><button data-act="undo" title="Reprendre cette construction">↺</button></div></div></div>';
  }

  function renderScreen() {
    var plan = ctx.state.plan;
    var at = plan.indexOf(focusId);
    var built = model.running(focusId);
    var sums = {}, changed = {}, assigned = 0;

    built.projects.forEach(function (entry) {
      var name = tabOf(model.buildingOf(entry.now.building));
      sums[name] = (sums[name] || 0) + entry.now.factories;
      if (entry.here) changed[name] = true;
      assigned += entry.now.factories;
    });
    built.stopped.forEach(function (entry) { changed[tabOf(model.buildingOf(entry.before.building))] = true; });

    var icon = $("#cs-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#cs-focus").textContent = (at + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#cs-date").textContent = ctx.dateOf(focusId) || "";
    $("#cs-prev").disabled = at <= 0;
    $("#cs-next").disabled = at >= plan.length - 1;
    $("#cs-total").textContent = assigned ? model.factoriesText(assigned) + " en construction" : "Aucune construction";

    dialog.querySelectorAll(".ps-tab").forEach(function (button) {
      var name = button.dataset.tab;
      button.classList.toggle("on", name === tab);
      button.classList.toggle("changed", !!changed[name]);
      button.querySelector(".count").textContent = sums[name] || "";
    });

    var mine = built.projects.filter(function (e) { return tabOf(model.buildingOf(e.now.building)) === tab; });
    var gone = built.stopped.filter(function (e) { return tabOf(model.buildingOf(e.before.building)) === tab; });
    projectsEl.innerHTML =
      (mine.length ? "" : '<div class="ps-empty">Aucune construction à cette date.</div>') +
      mine.map(card).join("") +
      '<button class="ps-add" data-act="add">+ Ajouter une construction</button>' +
      (gone.length ? '<div class="ps-section">Arrêtées à cette date</div>' + gone.map(stoppedCard).join("") : "");

    renderPicker();
  }

  /* The building list, kept to the tab's group. */
  function renderPicker() {
    pickerEl.classList.toggle("hidden", !picking);
    if (!picking) return;
    var q = $("#cons-q").value.trim().toLowerCase();
    listEl.querySelectorAll(".row").forEach(function (row) {
      var match = row.dataset.group === tab && (!q || row.dataset.name.indexOf(q) !== -1);
      row.classList.toggle("hidden", !match);
    });
  }

  function projectNow(projectId) {
    return model.running(focusId).projects.map(function (e) { return e.now; })
      .filter(function (project) { return project.project === projectId; })[0] || null;
  }

  /* --- editing ----------------------------------------------------------- */

  function step(projectId, field, by) {
    var project = projectNow(projectId);
    if (!project) return;
    var patch = {};
    patch[field] = Math.max(1, project[field] + by);
    model.set(focusId, projectId, patch);
  }

  /* Clicking a slot sets the factories up to it; clicking the last one lit takes it back. */
  function pickSlot(slot) {
    var projectId = slot.closest(".ps-card").dataset.project;
    var project = projectNow(projectId);
    if (!project) return;
    var n = +slot.dataset.n;
    if (n === project.factories) n = Math.max(1, n - 1);
    if (n !== project.factories) model.set(focusId, projectId, { factories: n });
  }

  projectsEl.addEventListener("click", function (e) {
    var slot = e.target.closest(".ps-grid .g[data-n]");
    if (slot) { pickSlot(slot); return; }
    var button = e.target.closest("button");
    if (!button) return;
    if (button.dataset.act === "add") {
      picking = true;
      renderScreen();
      $("#cons-q").focus();
      return;
    }
    var cardEl = button.closest(".ps-card");
    if (!cardEl) return;
    var projectId = cardEl.dataset.project;
    var by = e.shiftKey ? 5 : 1;
    switch (button.dataset.act) {
      case "levels-minus": step(projectId, "levels", -by); break;
      case "levels-plus": step(projectId, "levels", by); break;
      case "factories-minus": step(projectId, "factories", -by); break;
      case "factories-plus": step(projectId, "factories", by); break;
      case "stop": model.set(focusId, projectId, { factories: 0 }); break;
      case "undo": model.undo(focusId, projectId); break;
      case "remove": model.remove(projectId); break;
    }
  });

  /* A number typed in a card is kept on Enter or on leaving the box; a state on picking it. */
  projectsEl.addEventListener("change", function (e) {
    var cardEl = e.target.closest(".ps-card");
    if (!cardEl) return;
    var projectId = cardEl.dataset.project;
    if (e.target.matches("select[data-act=state]")) {
      model.set(focusId, projectId, { state: e.target.value });
      return;
    }
    var box = e.target.closest(".ps-n");
    if (!box) return;
    var n = parseInt(box.value, 10);
    var patch = {};
    patch[box.dataset.field] = n;
    if (n >= 1) model.set(focusId, projectId, patch); else renderScreen();
  });

  /* A running card is dragged by its grip and dropped on another, before or after it
     by which half the pointer is over. */
  var dragged = null;

  function dropTarget(e) {
    var cardEl = e.target.closest(".ps-card[data-project]:not(.stopped)");
    if (!dragged || !cardEl || cardEl.dataset.project === dragged) return null;
    var box = cardEl.getBoundingClientRect();
    return { el: cardEl, after: e.clientY > box.top + box.height / 2 };
  }

  function clearMarks() {
    projectsEl.querySelectorAll(".drop-before, .drop-after").forEach(function (el) {
      el.classList.remove("drop-before", "drop-after");
    });
  }

  projectsEl.addEventListener("dragstart", function (e) {
    var grip = e.target.closest(".cs-grip");
    if (!grip) return;
    var cardEl = grip.closest(".ps-card");
    dragged = cardEl.dataset.project;
    e.dataTransfer.effectAllowed = "move";
    e.dataTransfer.setData("text/plain", dragged);
    e.dataTransfer.setDragImage(cardEl, 20, 20);
    cardEl.classList.add("dragging");
  });

  projectsEl.addEventListener("dragover", function (e) {
    var target = dropTarget(e);
    clearMarks();
    if (!target) return;
    e.preventDefault();
    target.el.classList.add(target.after ? "drop-after" : "drop-before");
  });

  projectsEl.addEventListener("drop", function (e) {
    var target = dropTarget(e);
    if (!target) return;
    e.preventDefault();
    var from = dragged;
    dragged = null;
    model.move(from, target.el.dataset.project, target.after);
  });

  projectsEl.addEventListener("dragend", function () {
    dragged = null;
    clearMarks();
    projectsEl.querySelectorAll(".dragging").forEach(function (el) { el.classList.remove("dragging"); });
  });

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row || !picking) return;
    model.add(focusId, row.dataset.id, stateSelect.value);
    picking = false;
    renderScreen();
  });

  dialog.querySelectorAll(".ps-tab").forEach(function (button) {
    button.addEventListener("click", function () {
      tab = button.dataset.tab;
      renderScreen();
    });
  });

  function go(by) {
    var plan = ctx.state.plan;
    var next = plan[plan.indexOf(focusId) + by];
    if (next === undefined) return;
    focusId = next;
    picking = false;
    ctx.select(next);
  }

  $("#cs-prev").addEventListener("click", function () { go(-1); });
  $("#cs-next").addEventListener("click", function () { go(1); });
  $("#cs-close").addEventListener("click", function () { dialog.close(); });
  $("#cs-picker-close").addEventListener("click", function () { picking = false; renderScreen(); });
  $("#cons-q").addEventListener("input", function () { renderScreen(); });
  // Escape closes the building list first, the screen after.
  dialog.addEventListener("cancel", function (e) {
    if (!picking) return;
    e.preventDefault();
    picking = false;
    renderScreen();
  });
  dialog.addEventListener("close", function () { focusId = null; picking = false; });

  return {
    /* Opens the screen at a focus's date, on the tab of the first project it changes. */
    open: function (id) {
      focusId = id;
      picking = false;
      var built = model.running(id);
      var changed = built.projects.filter(function (e) { return e.here; })
        .map(function (e) { return tabOf(model.buildingOf(e.now.building)); })
        .concat(built.stopped.map(function (e) { return tabOf(model.buildingOf(e.before.building)); }));
      if (changed.length) tab = changed[0];
      if (!dialog.open) dialog.showModal();
      renderScreen();
    },

    /* Draws the screen again after an edit, or closes it if its focus has left the plan. */
    render: function () {
      if (!dialog.open || focusId === null) return;
      if (ctx.state.plan.indexOf(focusId) === -1) { dialog.close(); return; }
      renderScreen();
    }
  };
};
