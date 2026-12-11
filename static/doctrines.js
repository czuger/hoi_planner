/* The doctrines: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.doctrinePane(ctx)` once. What is edited here is
 * `ctx.state.doctrines`, {focus id: [doctrine ids]}: a doctrine is picked from the date of the
 * focus it is written on. It costs experience, not time, so nothing is dated by it.
 *
 * A folder (Terre, Mer, Air) holds one grand doctrine at a time and each of its tracks one
 * subdoctrine: that is a doctrine's slot. Picking another for a slot already held is a switch,
 * which the game allows, so a pick only says what it replaces (Germany's starting doctrines
 * hold their slots from the start); two for one slot on the same line is what warns. These
 * rules live only here.
 *
 * The column holds a 📜 on the focuses that pick a doctrine, which opens the doctrine screen
 * (`doctrine_screen.js`) at that date; a faint one shows on the others when hovered.
 */

window.Planner.doctrinePane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var linesEl = document.querySelector("#lines");
  var catalog = {};   // doctrine id -> {id, name, icon, folder, slot, grand, starting, details, search}
  var order = [];     // doctrine ids, in page order
  var starting = [];  // the doctrines Germany starts with, in page order

  document.querySelectorAll("#doct-list .row").forEach(function (row) {
    var doctrine = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: row.dataset.icon || "",
      folder: row.dataset.folder,
      slot: row.dataset.slot,
      grand: row.hasAttribute("data-grand"),
      starting: row.hasAttribute("data-starting"),
      details: row.title,
      search: row.dataset.name
    };
    catalog[doctrine.id] = doctrine;
    order.push(doctrine.id);
    if (doctrine.starting) starting.push(doctrine.id);
  });

  function attached() { return ctx.state.doctrines; }
  function attachedTo(focusId) { return attached()[focusId] || []; }

  /* A doctrine a lost catalog entry still names. */
  function doctrineOf(id) {
    return catalog[id] ||
      { id: id, name: id.replace(/_/g, " "), icon: "", folder: "", slot: id, grand: false, details: "", search: "" };
  }

  /* Where a doctrine sits: one per folder and track, the grand doctrines being a track of
     their own. */
  function slotKey(doctrine) { return doctrine.folder + "|" + doctrine.slot; }

  function slotName(doctrine) {
    return doctrine.grand ? doctrine.folder + " · grande doctrine" : doctrine.folder + " › " + doctrine.slot;
  }

  /* Who holds each slot from the start: Germany's starting doctrines. */
  function startingHolders() {
    var holders = Object.create(null);
    starting.forEach(function (id) { holders[slotKey(catalog[id])] = id; });
    return holders;
  }

  /* Walks the plan line by line, pick by pick, and says for each planned doctrine what it
     replaces and whether its line picks two for one slot; `holders` comes back as the slots
     stand once the line at `last` is done (-1: at the start; the whole plan when it is past
     the end). */
  function walk(last) {
    var holders = startingHolders();
    var notes = {};  // doctrine id -> {replaces, clash}
    var plan = ctx.state.plan;
    for (var i = 0; i < plan.length && i <= last; i++) {
      var onLine = Object.create(null);
      attachedTo(plan[i]).forEach(function (id) {
        var key = slotKey(doctrineOf(id));
        var held = holders[key];
        notes[id] = { replaces: held && held !== id ? held : null, clash: onLine[key] || null };
        onLine[key] = id;
        holders[key] = id;
      });
    }
    return { holders: holders, notes: notes };
  }

  /* Why a picked doctrine warns: another one for its slot on its line. */
  function clashWhy(id, note) {
    if (!note || !note.clash) return "";
    var doctrine = doctrineOf(id);
    return "Deux doctrines pour l'emplacement « " + slotName(doctrine) + " » sur cette ligne : " +
      doctrineOf(note.clash).name + " et " + doctrine.name;
  }

  /* --- the plan at one focus ---------------------------------------------- */

  /* Where everything stands at `focusId`: `lineOf`, the focus each picked doctrine is on;
     `before` and `after`, who holds each slot before and after this line; `notes`, what each
     pick replaces and whether it clashes. */
  function at(focusId) {
    var plan = ctx.state.plan;
    var index = plan.indexOf(focusId);
    var lineOf = Object.create(null);
    plan.forEach(function (id) {
      attachedTo(id).forEach(function (doctrineId) { lineOf[doctrineId] = id; });
    });
    return {
      lineOf: lineOf,
      before: walk(index - 1).holders,
      after: walk(index).holders,
      notes: walk(Infinity).notes
    };
  }

  /* Picks a doctrine on `focusId`, moving it there if another focus had it, or takes it
     back if that focus already had it; returns the focus it was on, or null. */
  function toggle(focusId, id) {
    var from = null;
    Object.keys(attached()).forEach(function (other) {
      if (attachedTo(other).indexOf(id) !== -1) from = other;
    });
    Planner.detach(attached(), id);
    if (from !== focusId) attached()[focusId] = attachedTo(focusId).concat([id]);
    ctx.edited();
    return from;
  }

  /* --- the column -------------------------------------------------------- */

  /* Fills the doctrine cell of every line; says how many there are. */
  function renderCells() {
    var notes = walk(Infinity).notes;
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var items = attachedTo(lineEl.dataset.focus).map(function (id) {
        var note = notes[id];
        return {
          text: doctrineOf(id).name + (note && note.replaces ? " (remplace " + doctrineOf(note.replaces).name + ")" : ""),
          reason: clashWhy(id, note)
        };
      });
      var warned = items.filter(function (item) { return item.reason; }).length;
      count += items.length;
      broken += warned;
      var title = items.length
        ? "Doctrines prises à cette date :\n" + items.map(function (item) {
            return item.text + (item.reason ? " ⚠ " + item.reason : "");
          }).join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir les doctrines à cette date";
      lineEl.querySelector(".doct").innerHTML =
        '<button class="opener' + (items.length ? " on" : "") + (warned ? " broken" : "") +
        '" data-act="doctrines" title="' + esc(title) + '">📜' +
        (items.length > 1 ? '<span class="n">' + items.length + "</span>" : "") + "</button>";
    });
    return { count: count, broken: broken };
  }

  var screen = Planner.doctrineScreen(ctx, {
    catalog: catalog,
    order: order,
    at: at,
    slotKey: slotKey,
    doctrineOf: doctrineOf,
    clashWhy: clashWhy,
    toggle: toggle
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".doct .opener");
    if (button) screen.open(button.closest(".line").dataset.focus);
  });

  return {
    /* Redraws the column, and the screen when it is open; returns what the plan's total
       says. */
    render: function () {
      var picked = renderCells();
      screen.render();
      return picked;
    }
  };
};
