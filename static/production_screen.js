/* The production screen: what runs at one focus's date, drawn the way the game draws its
 * production view, in four tabs (equipment, armour, air, navy), one card per line.
 *
 * `production.js` makes it once, handing it the plan's production `model`. Every edit made here is
 * written on the screen's focus, through `model.set` and friends, which call `ctx.edited`; the
 * redraw that follows comes back through `render`. Adding an item, or switching a line to
 * another, picks from the item list drawn in the dialog (`#prod-list`), which only offers what
 * the tab's research areas unlock, and in the Blindés, Aviation and Marine tabs the plan's tank,
 * aircraft and ship designs made by then, which the tab lists above its lines (`ctx.designs`, the design
 * screen opening over this one).
 */

window.Planner.productionScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#prod-screen");
  var linesEl = $("#ps-lines");
  var listEl = $("#prod-list");
  var pickerEl = $("#ps-picker");
  var designers = ctx.designers;
  /* The game's grid: five slots a row, three rows of factories, two of dockyards. */
  var COLUMNS = 5;
  var SCALES = [10, 5, 1];
  var scales = {};  // line id -> factories per slot, once picked; the page forgets it

  /* The tab each research area is drawn in, and the designers a line of it is offered first. */
  var TAB_OF = { "Blindés": "armor", "Aviation": "air", "Marine": "naval" };
  var DESIGNERS_FOR = {
    land: "Materiel designers",
    armor: "Tank designers",
    air: "Aircraft designers",
    naval: "Ship designers"
  };

  var focusId = null;
  var tab = "land";
  var picking = null;  // null, {add: true} or {line: id}: what a click in the item list does

  function tabOf(item) { return TAB_OF[item.domain] || "land"; }

  /* --- drawing ----------------------------------------------------------- */

  function slotCount(naval) { return COLUMNS * (naval ? 2 : 3); }

  /* How many factories a slot of this line stands for: the one picked, or else the
     smallest that fits them all in the grid. */
  function scaleOf(lineId, n, naval) {
    if (scales[lineId]) return scales[lineId];
    var fits = SCALES.slice().reverse().filter(function (k) { return Math.ceil(n / k) <= slotCount(naval); });
    return fits.length ? fits[0] : SCALES[0];
  }

  /* The factories as the game draws them: a fixed grid of slots, green military factories or
     blue dockyards in the used ones, each standing for `scale` of them, the last filled in
     proportion; what the grid cannot hold is a number in its last slot. Each slot holds the
     count clicking it sets: up to and including it. */
  function grid(n, naval, scale) {
    var icon = '<svg viewBox="0 0 16 16"><use href="' + (naval ? "#ps-dockyard" : "#ps-factory") + '"/></svg>';
    var slots = slotCount(naval);
    var html = "";
    for (var i = 0; i < slots; i++) {
      var filled = Math.max(0, Math.min(scale, n - i * scale));
      var upTo = Math.min(model.maxFactories, (i + 1) * scale);
      var attrs = ' data-n="' + upTo + '" title="' + esc(model.factoriesText(upTo, naval)) + '"';
      if (!filled) html += '<span class="g off"' + attrs + '>' + icon + "</span>";
      else if (filled === scale) html += '<span class="g"' + attrs + '>' + icon + "</span>";
      else html += '<span class="g part"' + attrs + '>' + icon + '<span class="fill" style="width:' +
        Math.round(100 * filled / scale) + '%">' + icon + "</span></span>";
    }
    var rest = n - slots * scale;
    return '<div class="ps-grid' + (naval ? " naval" : "") + '" aria-hidden="true">' + html +
      (rest > 0 ? '<span class="ps-more">+' + rest + "</span>" : "") + "</div>";
  }

  function scaleButtons(lineId, scale) {
    return '<div class="ps-scales">' + SCALES.map(function (k) {
      return '<button data-act="scale" data-scale="' + k + '"' + (k === scale ? ' class="on"' : "") +
        ' title="Une icône = ' + k + '">×' + k + "</button>";
    }).join("") + "</div>";
  }

  function badge(entry) {
    var now = entry.now, was = entry.before;
    if (!entry.here) return "";
    if (!was) return '<span class="badge new">nouvelle</span>';
    var parts = [];
    if (was.equipment !== now.equipment) parts.push(model.itemOf(was.equipment).name + " →");
    if (was.factories !== now.factories) parts.push(was.factories + " → " + now.factories);
    if ((was.designer || null) !== (now.designer || null)) parts.push("concepteur");
    return '<span class="badge">' + esc(parts.join(" · ")) + "</span>";
  }

  /* One line as the game draws it: a bar with its name, designer, factories and actions, then
     its picture, the grid's scale and the grid. */
  function card(entry, researched) {
    var now = entry.now;
    var item = model.itemOf(now.equipment);
    var reasons = [model.itemWhy(item, researched, focusId), designers.why(designers.of(now.designer), focusId)]
      .filter(Boolean).join(". ");
    var scale = scaleOf(now.line, now.factories, item.naval);
    var action = entry.born === focusId
      ? '<button data-act="remove" title="Supprimer cette ligne">✕</button>'
      : (entry.here ? '<button data-act="undo" title="Annuler la modification faite à cette date">↺</button>' : "") +
        '<button data-act="stop" title="Arrêter cette ligne à cette date">⏹</button>';
    return '<div class="ps-card' + (item.naval ? " naval" : "") + (entry.here ? " here" : "") +
      (reasons ? " broken" : "") + '" data-line="' + esc(now.line) + '">' +
      '<div class="ps-top">' +
      Planner.grip +
      '<span class="nm" title="' + esc(item.name) + '">' + esc(item.name) + "</span>" +
      badge(entry) +
      (reasons ? Planner.warn(reasons) : "") +
      designers.slot(designers.of(now.designer), "+ concepteur") +
      '<span class="grow"></span>' +
      '<div class="ps-count">' +
      '<button data-act="minus" title="Une usine de moins (Maj : 5)">−</button>' +
      '<input type="number" class="ps-n" min="1" max="' + model.maxFactories + '" value="' + now.factories +
      '" title="' + esc(model.factoriesText(now.factories, item.naval)) + '">' +
      '<button data-act="plus" title="Une usine de plus (Maj : 5)">+</button></div>' +
      '<div class="ps-actions">' + action + "</div></div>" +
      '<div class="ps-bottom">' +
      '<button class="ps-item" data-act="switch" title="Changer d\'équipement">' +
      '<span class="ps-type">' + esc(item.domain || "Équipement") + "</span>" +
      (item.icon ? '<img src="' + esc(item.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      (item.cost ? '<span class="ps-cost">coût ' + esc(item.cost) + "</span>" : "") +
      "</button>" +
      scaleButtons(now.line, scale) +
      grid(now.factories, item.naval, scale) +
      "</div></div>";
  }

  function stoppedCard(entry) {
    var item = model.itemOf(entry.before.equipment);
    return '<div class="ps-card stopped" data-line="' + esc(entry.now.line) + '">' +
      '<div class="ps-top"><span class="nm">' + esc(item.name) + "</span>" +
      '<span class="badge">arrêtée ici · ' + esc(model.factoriesText(entry.before.factories, item.naval)) +
      '</span><span class="grow"></span>' +
      '<div class="ps-actions"><button data-act="undo" title="Reprendre cette ligne">↺</button></div></div></div>';
  }

  function renderScreen() {
    var plan = ctx.state.plan;
    var at = plan.indexOf(focusId);
    var walk = model.running(focusId);
    var researched = ctx.technologies.researchedThrough(focusId);
    var sums = { land: 0, armor: 0, air: 0, naval: 0 };
    var changed = { land: false, armor: false, air: false, naval: false };
    var factories = 0, dockyards = 0;

    walk.lines.forEach(function (entry) {
      var item = model.itemOf(entry.now.equipment);
      sums[tabOf(item)] += entry.now.factories;
      if (entry.here) changed[tabOf(item)] = true;
      if (item.naval) dockyards += entry.now.factories; else factories += entry.now.factories;
    });
    walk.stopped.forEach(function (entry) { changed[tabOf(model.itemOf(entry.before.equipment))] = true; });

    var icon = $("#ps-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#ps-focus").textContent = (at + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#ps-date").textContent = ctx.dateOf(focusId) || "";
    $("#ps-prev").disabled = at <= 0;
    $("#ps-next").disabled = at >= plan.length - 1;
    $("#ps-total").textContent = model.total(factories, dockyards) || "Aucune production";

    dialog.querySelectorAll(".ps-tab").forEach(function (button) {
      var name = button.dataset.tab;
      button.classList.toggle("on", name === tab);
      button.classList.toggle("changed", changed[name]);
      button.querySelector(".count").textContent = sums[name] || "";
    });

    var mine = walk.lines.filter(function (e) { return tabOf(model.itemOf(e.now.equipment)) === tab; });
    var gone = walk.stopped.filter(function (e) { return tabOf(model.itemOf(e.before.equipment)) === tab; });
    linesEl.innerHTML =
      (ctx.designs.kindForTab(tab) ? designStrip(ctx.designs.kindForTab(tab)) : "") +
      (mine.length ? "" : '<div class="ps-empty">Aucune ligne de production à cette date.</div>') +
      mine.map(function (entry) { return card(entry, researched); }).join("") +
      '<button class="ps-add" data-act="add">+ Ajouter une production</button>' +
      (gone.length ? '<div class="ps-section">Arrêtées à cette date</div>' + gone.map(stoppedCard).join("") : "");

    renderPicker(researched);
  }

  /* The plan's designs of `kind`, as the Blindés, Aviation or Marine tab lists them above its lines:
     those made on this focus or an earlier one, then, faded, those made later. */
  function designStrip(kind) {
    var plan = ctx.state.plan;
    var at = plan.indexOf(focusId);
    var chips = ctx.designs.all(kind).map(function (entry) {
      var design = entry.design;
      var line = plan.indexOf(entry.focusId);
      var why = ctx.designs.reasons(design, entry.focusId).join(". ");
      var chassis = ctx.designs.chassisOf(design);
      var when = entry.focusId === focusId ? "faite ici" : "ligne " + (line + 1);
      return '<button class="tk-chip' + (entry.focusId === focusId ? " here" : "") + (line > at ? " later" : "") +
        (why ? " broken" : "") + '" data-act="design" data-design="' + esc(design.design) + '" title="' +
        esc(ctx.designs.nameOf(design) + " — " + chassis.name + " · coût " + ctx.designs.costText(design) +
          (why ? "\n⚠ " + why : "") + "\n(cliquer pour ouvrir)") + '">' +
        (chassis.icon ? '<img src="' + esc(chassis.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
        '<span class="nm">' + esc(ctx.designs.nameOf(design)) + "</span>" +
        '<span class="sub">' + esc(when) + " · " + esc(ctx.designs.costText(design)) + "</span>" +
        (why ? '<span class="warn">⚠</span>' : "") + "</button>";
    }).join("");
    return '<div class="tk-strip"><span class="ps-section">Conceptions</span>' + chips +
      '<button class="tk-new" data-act="new-design" data-kind="' + kind + '" title="Concevoir un ' +
      ctx.designs.nounOf(kind) + ' sur ce focus">+ Nouvelle conception</button></div>';
  }

  /* The designs a line can be switched to or started on: made on this focus or an earlier one. */
  function renderDesignRows(current) {
    var box = $("#prod-designs");
    var plan = ctx.state.plan;
    var at = plan.indexOf(focusId);
    var q = $("#prod-q").value.trim().toLowerCase();
    var kind = ctx.designs.kindForTab(tab);
    var rows = !kind ? [] : ctx.designs.all(kind).filter(function (entry) {
      var name = ctx.designs.nameOf(entry.design);
      return plan.indexOf(entry.focusId) <= at && (!q || name.toLowerCase().indexOf(q) !== -1) &&
        !(current && current.equipment === "design:" + entry.design.design);
    }).map(function (entry) {
      var design = entry.design;
      var chassis = ctx.designs.chassisOf(design);
      return '<div class="row" data-id="design:' + esc(design.design) + '" title="' +
        esc(ctx.designs.nameOf(design) + " — " + chassis.name) + '">' +
        (chassis.icon ? '<img src="' + esc(chassis.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
        '<span class="nm">' + esc(ctx.designs.nameOf(design)) + "</span>" +
        '<span class="facts">coût ' + esc(ctx.designs.costText(design)) + "</span>" +
        '<span class="add">' + (current ? "⇄" : "+") + "</span></div>";
    });
    box.innerHTML = rows.length ? '<div class="domain">Conceptions du plan</div>' + rows.join("") : "";
    box.classList.toggle("hidden", !rows.length);
  }

  /* The item list, kept to the tab's research areas. */
  function renderPicker(researched) {
    pickerEl.classList.toggle("hidden", !picking);
    if (!picking) return;
    var q = $("#prod-q").value.trim().toLowerCase();
    var onlyReady = $("#prod-ready").checked;
    var current = picking.line ? lineNow(picking.line) : null;
    $("#ps-picker-title").textContent = current
      ? "Remplacer " + model.itemOf(current.equipment).name + " par…"
      : "Ajouter une production";

    listEl.querySelectorAll(".row").forEach(function (row) {
      var item = model.catalog[row.dataset.id];
      var reason = model.itemWhy(item, researched, focusId);
      var match = tabOf(item) === tab &&
                  (!q || row.dataset.name.indexOf(q) !== -1) &&
                  !(onlyReady && reason) &&
                  !(current && current.equipment === item.id);
      row.classList.toggle("hidden", !match);
      row.classList.toggle("locked", !!reason);
      row.title = reason || item.name + " — " + (item.naval ? "chantiers navals" : "usines militaires");
      row.querySelector(".add").textContent = reason ? "🔒" : (current ? "⇄" : "+");
    });

    // A heading with nothing left under it is noise.
    var head = null, used = false;
    function close() { if (head) head.classList.toggle("hidden", !used); used = false; }
    Array.prototype.forEach.call(listEl.children, function (el) {
      if (el.classList.contains("domain")) { close(); head = el; }
      else if (!el.classList.contains("hidden")) used = true;
    });
    close();
    renderDesignRows(current);
  }

  function lineNow(lineId) {
    return model.running(focusId).lines.map(function (e) { return e.now; })
      .filter(function (line) { return line.line === lineId; })[0] || null;
  }

  /* --- editing ----------------------------------------------------------- */

  function step(lineId, by) {
    var line = lineNow(lineId);
    if (line) model.set(focusId, lineId, { factories: Math.max(1, line.factories + by) });
  }

  /* Clicking a slot sets the factories up to it; clicking the last one lit takes it back. */
  function pickSlot(slot) {
    var lineId = slot.closest(".ps-card").dataset.line;
    var line = lineNow(lineId);
    if (!line) return;
    var n = +slot.dataset.n;
    var scale = scaleOf(lineId, line.factories, model.itemOf(line.equipment).naval);
    if (n === line.factories) n = Math.max(1, n - scale);
    if (n !== line.factories) model.set(focusId, lineId, { factories: n });
  }

  /* A line dragged elsewhere is renumbered, and the scale picked for it goes along. */
  Planner.dragCards(linesEl, "line", function (lineId, target, after) {
    model.move(lineId, target, after, function (renamed) {
      var kept = {};
      Object.keys(scales).forEach(function (id) { if (renamed[id]) kept[renamed[id]] = scales[id]; });
      scales = kept;
    });
  });

  linesEl.addEventListener("click", function (e) {
    var slot = e.target.closest(".ps-grid .g[data-n]");
    if (slot) { pickSlot(slot); return; }
    var button = e.target.closest("button");
    if (!button) return;
    if (button.dataset.act === "add") {
      picking = { add: true };
      renderScreen();
      $("#prod-q").focus();
      return;
    }
    if (button.dataset.act === "design") { ctx.designs.open(button.dataset.design); return; }
    if (button.dataset.act === "new-design") { ctx.designs.create(focusId, button.dataset.kind); return; }
    var cardEl = button.closest(".ps-card");
    if (!cardEl) return;
    var lineId = cardEl.dataset.line;
    var by = e.shiftKey ? 5 : 1;
    switch (button.dataset.act) {
      case "scale": scales[lineId] = +button.dataset.scale; renderScreen(); break;
      case "minus": step(lineId, -by); break;
      case "plus": step(lineId, by); break;
      case "stop": model.set(focusId, lineId, { factories: 0 }); break;
      case "undo": model.undo(focusId, lineId); break;
      case "remove": model.remove(lineId); break;
      case "switch":
        picking = { line: lineId };
        renderScreen();
        $("#prod-q").focus();
        break;
      case "designer":
        designers.open(button, (lineNow(lineId) || {}).designer || null, function (designerId) {
          model.set(focusId, lineId, { designer: designerId });
        }, [DESIGNERS_FOR[tab]], focusId);
        break;
    }
  });

  /* A number typed in a card is kept on Enter or on leaving the box. */
  linesEl.addEventListener("change", function (e) {
    var box = e.target.closest(".ps-n");
    if (!box) return;
    var n = parseInt(box.value, 10);
    var lineId = box.closest(".ps-card").dataset.line;
    if (n >= 1) model.set(focusId, lineId, { factories: n }); else renderScreen();
  });

  function pickItem(e) {
    var row = e.target.closest(".row");
    if (!row || !picking) return;
    if (picking.line) {
      model.set(focusId, picking.line, { equipment: row.dataset.id });
    } else {
      model.add(focusId, row.dataset.id);
    }
    picking = null;
    renderScreen();
  }
  listEl.addEventListener("click", pickItem);
  $("#prod-designs").addEventListener("click", pickItem);

  dialog.querySelectorAll(".ps-tab").forEach(function (button) {
    button.addEventListener("click", function () {
      tab = button.dataset.tab;
      picking = null;
      renderScreen();
    });
  });

  function go(by) {
    var plan = ctx.state.plan;
    var next = plan[plan.indexOf(focusId) + by];
    if (next === undefined) return;
    focusId = next;
    picking = null;
    ctx.select(next);
  }

  $("#ps-prev").addEventListener("click", function () { go(-1); });
  $("#ps-next").addEventListener("click", function () { go(1); });
  $("#ps-close").addEventListener("click", function () { dialog.close(); });

  $("#ps-picker-close").addEventListener("click", function () { picking = null; renderScreen(); });
  $("#prod-q").addEventListener("input", function () { renderScreen(); });
  $("#prod-ready").addEventListener("change", function () { renderScreen(); });
  // Escape closes the item list first, the screen after.
  dialog.addEventListener("cancel", function (e) {
    if (!picking) return;
    e.preventDefault();
    picking = null;
    renderScreen();
  });
  dialog.addEventListener("close", function () { focusId = null; picking = null; });

  return {
    /* Opens the screen at a focus's date, on the tab it changes if it changes only one. */
    open: function (id) {
      focusId = id;
      picking = null;
      var walk = model.running(id);
      var tabs = walk.lines.filter(function (e) { return e.here; })
        .map(function (e) { return tabOf(model.itemOf(e.now.equipment)); })
        .concat(walk.stopped.map(function (e) { return tabOf(model.itemOf(e.before.equipment)); }));
      if (tabs.length) tab = tabs[0];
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
