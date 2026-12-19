/* The design screen: one design, drawn after the game's tank, aircraft or ship designer. A frame
 * (a chassis, an airframe or a hull), its slots in three columns as its kind lays them out
 * (`design_kinds.js`), a tank's engine and armor upgrades, and the production cost they add up
 * to.
 *
 * `designs.js` makes it once, handing it its `model`. It opens over the production screen, from
 * the Blindés, Aviation or Marine tab, and closes back onto it. Every edit goes through the model, which
 * calls `ctx.edited`; the redraw comes back through `render`. A slot clicked opens the list of
 * the modules it takes beside the board (`#tk-list`), kept to those fitting the frame. The
 * research a design is checked against is that of the focus it is made on.
 */

window.Planner.designScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#design-screen");
  var board = $("#tk-board");
  var pickerEl = $("#tk-picker");
  var listEl = $("#tk-list");

  var designId = null;
  var picking = null;  // the slot key whose modules the list offers

  function current() { return designId ? model.find(designId) : null; }

  function costParts(module) {
    var parts = [];
    if (module.cost) parts.push("+" + module.cost);
    if (module.cost_percent) parts.push((module.cost_percent > 0 ? "+" : "") + module.cost_percent + " %");
    return parts.join(" ");
  }

  /* --- drawing ------------------------------------------------------------- */

  function chassisSelect(design, kind, researched) {
    var known = !!kind.frameById[design.chassis];
    return '<select id="tk-chassis" title="Changer de ' + kind.frameNoun.toLowerCase() +
      ' : les modules qui n\'y vont plus sont retirés">' +
      (known ? "" : '<option value="' + esc(design.chassis) + '" selected>' + esc(model.chassisOf(design).name) + "</option>") +
      kind.frameGroups().map(function (group) {
        return '<optgroup label="' + esc(group.label) + '">' + group.frames.map(function (c) {
          var locked = c.special_project || !model.met(c.requires, researched);
          return '<option value="' + esc(c.id) + '"' + (c.id === design.chassis ? " selected" : "") + ">" +
            esc(c.name) + (locked ? " 🔒" : "") + " — " + c.cost + "</option>";
        }).join("") + "</optgroup>";
      }).join("") + "</select>";
  }

  function slotButton(design, slot, researched) {
    var id = design.modules[slot.key];
    var module = id ? model.moduleOf(design, id) : null;
    var why = module ? model.moduleWhy(module, slot.key, design, researched) : "";
    var note = module && module.special_project ? "Projet spécial : " + module.special_project : "";
    return '<div class="tk-slot' + (module ? "" : " vacant") + (why ? " broken" : "") +
      (picking === slot.key ? " on" : "") + '">' +
      '<button class="tk-pick" data-act="pick" data-key="' + slot.key + '" title="' +
      esc(module ? module.name + (note ? "\n" + note : "") : "Choisir un module") + '">' +
      '<span class="tk-label">' + esc(slot.label) + "</span>" +
      (module && module.icon ? '<img src="' + esc(module.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      '<span class="tk-nm">' + esc(module ? module.name : "— vide —") + "</span>" +
      (module ? '<span class="tk-cost">' + esc(costParts(module)) + "</span>" : "") +
      "</button>" +
      (why ? Planner.warn(why) : "") +
      (module ? '<button class="tk-clear" data-act="clear" data-key="' + slot.key + '" title="Vider l\'emplacement">✕</button>' : "") +
      "</div>";
  }

  function upgrade(design, kind, u, researched) {
    var slot = u.slot, field = u.field, label = u.label;
    var top = kind.maxLevel(slot, researched);
    var level = design[field];
    var why = level > top ? "Au plus +" + top + " à cette date" : "";
    return '<div class="tk-upgrade' + (why ? " broken" : "") + '">' +
      '<span class="tk-label">' + label + "</span>" +
      '<div class="ps-count">' +
      '<button data-act="down" data-field="' + field + '" title="Un niveau de moins">−</button>' +
      '<input type="number" class="ps-n" data-field="' + field + '" min="0" max="' + model.MAX_LEVEL +
      '" value="' + level + '">' +
      '<button data-act="up" data-field="' + field + '" title="Un niveau de plus">+</button></div>' +
      '<span class="sub">au plus +' + top + " · +" + kind.levelCost(slot) + " par niveau</span>" +
      (why ? Planner.warn(why) : "") + "</div>";
  }

  function renderBoard() {
    var found = current();
    if (!found) { dialog.close(); return; }
    var design = found.design;
    var kind = model.kindOf(design);
    var plan = ctx.state.plan;
    var researched = ctx.technologies.researchedThrough(found.focusId);
    var chassis = model.chassisOf(design);
    var chassisWhy = model.researchWhy(chassis.requires, researched);
    var reasons = model.reasons(design, found.focusId);

    var icon = $("#tk-icon");
    icon.src = chassis.icon || "";
    icon.hidden = !chassis.icon;
    $("#tk-title").textContent = model.nameOf(design);
    $("#tk-date").textContent = "Faite sur " + (plan.indexOf(found.focusId) + 1) + ". " +
      (ctx.focusName(found.focusId) || found.focusId) + (ctx.dateOf(found.focusId) ? " · " + ctx.dateOf(found.focusId) : "");
    $("#tk-cost").textContent = "Coût de production : " + model.costText(design);

    var slots = {};
    kind.slots(design).forEach(function (slot) { slots[slot.key] = slotButton(design, slot, researched); });
    var columns = kind.layout(design);
    var facts = kind.designFacts(design);
    var lines = model.linesBuilding(design.design);
    board.innerHTML =
      '<div class="tk-row">' +
      '<label class="tk-field">Nom <input id="tk-name" type="text" maxlength="60" value="' + esc(design.name || "") +
      '" placeholder="' + esc(chassis.name) + '"></label>' +
      '<label class="tk-field">' + esc(kind.frameNoun) + " " + chassisSelect(design, kind, researched) + "</label>" +
      (chassisWhy ? Planner.warn(chassisWhy) : "") +
      '<span class="grow"></span>' +
      '<button data-act="remove" class="tk-remove" title="Supprimer cette conception' +
      (lines ? " (" + lines + " ligne(s) de production la nomment)" : "") + '">Supprimer</button>' +
      "</div>" +
      '<div class="tk-layout">' +
      columns.map(function (keys, at) {
        var head = at ? "" :
          '<div class="tk-chassis">' + (chassis.icon ? '<img src="' + esc(chassis.icon) + '" alt="">' : "") +
          '<span class="sub">' + esc(kind.frameNote(chassis)) + "</span>" +
          (facts ? '<span class="sub tk-facts' + (facts.heavy ? " heavy" : "") + '"' +
            (facts.heavy ? ' title="Plus lourd que la poussée de ses moteurs"' : "") + ">" + esc(facts.text) + "</span>" : "") +
          "</div>";
        return '<div class="tk-col' + (at ? "" : " tk-main") + '">' + head +
          keys.map(function (key) { return slots[key] || ""; }).join("") + "</div>";
      }).join("") +
      "</div>" +
      (kind.upgrades.length
        ? '<div class="tk-row tk-upgrades">' +
          kind.upgrades.map(function (u) { return upgrade(design, kind, u, researched); }).join("") + "</div>"
        : "") +
      (reasons.length
        ? '<div class="tk-reasons">' + reasons.map(function (r) { return "<div>⚠ " + esc(r) + "</div>"; }).join("") + "</div>"
        : "");
    renderPicker(design, kind, researched);
  }

  /* The modules the open slot takes, those not fitting the frame left out. */
  function renderPicker(design, kind, researched) {
    var slot = picking ? kind.slots(design).filter(function (s) { return s.key === picking; })[0] : null;
    if (!slot) picking = null;
    pickerEl.classList.toggle("hidden", !picking);
    if (!picking) return;
    $("#tk-picker-title").textContent = slot.label;
    var q = $("#tk-q").value.trim().toLowerCase();
    var onlyReady = $("#tk-ready").checked;
    var rows = kind.modules.filter(function (m) {
      return kind.takes(m, slot) && !kind.fitWhy(m, slot.key, design) &&
        (!q || m.name.toLowerCase().indexOf(q) !== -1);
    }).map(function (m) {
      var why = model.moduleWhy(m, slot.key, design, researched);
      if (onlyReady && why) return "";
      var here = design.modules[slot.key] === m.id;
      var title = m.name + (why ? " — " + why : "") + (m.special_project ? "\nProjet spécial : " + m.special_project : "");
      return '<div class="row' + (why ? " locked" : "") + (here ? " on" : "") + '" data-id="' + esc(m.id) +
        '" title="' + esc(title) + '">' +
        (m.icon ? '<img src="' + esc(m.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
        '<span class="nm">' + esc(m.name) + "</span>" +
        '<span class="facts">' + esc([costParts(m), kind.moduleFacts(m)].filter(Boolean).join(" · ")) + "</span>" +
        '<span class="add">' + (here ? "✓" : why ? "🔒" : "+") + "</span></div>";
    }).join("");
    listEl.innerHTML = rows || '<div class="ps-empty">Aucun module ne va ici.</div>';
  }

  /* --- editing ------------------------------------------------------------- */

  function level(field, value) {
    var patch = {};
    patch[field] = Math.max(0, Math.min(model.MAX_LEVEL, value));
    model.set(designId, patch);
  }

  board.addEventListener("click", function (e) {
    var button = e.target.closest("button");
    var found = current();
    if (!button || !found) return;
    var design = found.design;
    switch (button.dataset.act) {
      case "pick":
        picking = picking === button.dataset.key ? null : button.dataset.key;
        renderBoard();
        if (picking) $("#tk-q").focus();
        break;
      case "clear": model.setModule(designId, button.dataset.key, null); break;
      case "down": level(button.dataset.field, design[button.dataset.field] - (e.shiftKey ? 5 : 1)); break;
      case "up": level(button.dataset.field, design[button.dataset.field] + (e.shiftKey ? 5 : 1)); break;
      case "remove":
        if (!window.confirm("Supprimer la conception « " + model.nameOf(design) + " » ?")) return;
        model.remove(designId);
        dialog.close();
        break;
    }
  });

  board.addEventListener("change", function (e) {
    if (e.target.id === "tk-chassis") model.set(designId, { chassis: e.target.value });
    else if (e.target.id === "tk-name") model.set(designId, { name: e.target.value.trim() });
    else if (e.target.dataset.field) level(e.target.dataset.field, parseInt(e.target.value, 10) || 0);
  });

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row || !picking) return;
    var key = picking;
    picking = null;
    model.setModule(designId, key, row.dataset.id);
  });

  $("#tk-close").addEventListener("click", function () { dialog.close(); });
  $("#tk-picker-close").addEventListener("click", function () { picking = null; renderBoard(); });
  $("#tk-q").addEventListener("input", function () { renderBoard(); });
  $("#tk-ready").addEventListener("change", function () { renderBoard(); });
  // Escape closes the module list first, the screen after.
  dialog.addEventListener("cancel", function (e) {
    if (!picking) return;
    e.preventDefault();
    picking = null;
    renderBoard();
  });
  dialog.addEventListener("close", function () { designId = null; picking = null; });

  return {
    /* Opens a design. */
    open: function (id) {
      designId = id;
      picking = null;
      $("#tk-q").value = "";
      if (!dialog.open) dialog.showModal();
      renderBoard();
    },

    /* Draws the screen again after an edit, or closes it if its design has left the plan. */
    render: function () {
      if (!dialog.open || designId === null) return;
      // The name box is not redrawn under the cursor.
      if (document.activeElement && document.activeElement.id === "tk-name") return;
      renderBoard();
    }
  };
};
