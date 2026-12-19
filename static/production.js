/* Production: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.productionPane(ctx)` once. A plan keeps, on each focus
 * that changes production, a snapshot of every line it changes as the line stands from its date
 * (`ctx.state.production`, {focus id: [{line, equipment, factories, designer}]}): the first
 * snapshot of a line down the plan starts it, each later one replaces it, and one with no factory
 * stops it. So what runs at a focus is a walk down the plan to it (`running`), made by
 * `snapshots.js`, which `construction.js` shares, and by `src/domain/snapshot.rs`, the server's
 * copy for the exported file and its text: change the rule in one and change it in the other.
 *
 * The column holds a 🔧 on the focuses that change something, which opens the production screen
 * (`production_screen.js`) at that date; a faint one shows on the others when hovered. An item
 * can be produced on a line once the technology unlocking it is researched by then (planned on
 * that line or an earlier one, or counted as owned from the start: `ctx.technologies`). A line can
 * also build a tank or aircraft design of the plan (`design:<id>`, `ctx.designs`) from the focus it is made on;
 * the designs a focus makes light its 🔧 too.
 */

window.Planner.productionPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var linesEl = document.querySelector("#lines");
  var picker = ctx.designers;
  var MAX_FACTORIES = 500;
  var catalog = {};  // item id -> {id, name, icon, technology, domain, cost, naval}
  var order = [];    // item ids, in page order

  document.querySelectorAll("#prod-list .row").forEach(function (row) {
    var image = row.querySelector("img");
    catalog[row.dataset.id] = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: image ? image.getAttribute("src") : "",
      technology: row.dataset.technology,
      domain: row.dataset.domain,
      cost: row.dataset.cost,
      naval: row.hasAttribute("data-naval")
    };
    order.push(row.dataset.id);
  });

  function attached() { return ctx.state.production; }

  /* An item of the catalog, a design of the plan, or what a lost catalog entry still names. */
  function itemOf(id) {
    return catalog[id] || ctx.designs.item(id) ||
      { id: id, name: id.replace(/_/g, " "), icon: "", technology: null, domain: "", cost: "", naval: false };
  }

  /* Why an item cannot be produced at a focus yet, in words; empty when it can. */
  function itemWhy(item, researched, focusId) {
    if (item.design) return ctx.designs.buildWhy(item.design, focusId);
    if (!item.technology || researched[item.technology]) return "";
    return "Nécessite " + ctx.technologies.nameOf(item.technology);
  }

  var walk = Planner.snapshots({
    key: "line",
    fields: ["equipment", "factories", "designer"],
    prefix: "l",
    byId: true,
    attached: attached,
    plan: function () { return ctx.state.plan; }
  });

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function factoriesText(n, naval) {
    return naval ? plural(n, "chantier", "chantiers") : plural(n, "usine", "usines");
  }

  function total(factories, dockyards) {
    var parts = [];
    if (factories) parts.push(factoriesText(factories, false));
    if (dockyards) parts.push(factoriesText(dockyards, true));
    return parts.join(" · ");
  }

  /* --- the walk down the plan (`snapshots.js`) ------------------------------- */

  /* What runs once `focusId` is done, or at the end of the plan when it is null:
     `lines`, the lines running, each {now, before, born, here}, and `stopped`,
     the lines this focus stops, each {now, before}. */
  function running(focusId) {
    var made = walk.running(focusId);
    return { lines: made.items, stopped: made.stopped };
  }

  /* --- editing ----------------------------------------------------------- */

  /* Changes a line from `focusId` on, what it changes carried down the plan. */
  function set(focusId, lineId, patch) {
    if (patch.factories) patch.factories = Math.max(0, Math.min(MAX_FACTORIES, patch.factories));
    if (walk.set(focusId, lineId, patch)) ctx.edited();
  }

  /* Starts a line on `focusId`; returns its id. */
  function add(focusId, equipment) {
    var id = walk.add(focusId, { equipment: equipment, factories: 1, designer: null });
    ctx.edited();
    return id;
  }

  /* Takes this focus's change of a line back. */
  function undo(focusId, lineId) {
    walk.undo(focusId, lineId);
    ctx.edited();
  }

  /* Takes a line out of the plan, every snapshot of it. */
  function remove(lineId) {
    var others = walk.remove(lineId);
    if (others) ctx.say("Ligne retirée, avec ses " + others + " modification(s) plus bas.", true);
    ctx.edited();
  }

  /* Moves a line just before `target`, or just after it when `after`; `renamed`
     is handed {old id: new id} before the redraw. */
  function move(lineId, target, after, renamed) {
    var ids = walk.move(lineId, target, after);
    if (!ids) return;
    renamed(ids);
    ctx.edited();
  }

  /* --- what a focus changes, in words ---------------------------------------- */

  /* Why a line set or changed at `focusId` warns; empty when it does not. */
  function lineWhy(line, was, focusId, researched) {
    var reasons = [];
    if (!was || was.equipment !== line.equipment) reasons.push(itemWhy(itemOf(line.equipment), researched, focusId));
    if (line.designer && (!was || was.designer !== line.designer)) {
      reasons.push(picker.why(picker.of(line.designer), focusId));
    }
    return reasons.filter(Boolean).join(". ");
  }

  function describe(now, was) {
    var item = itemOf(now.equipment);
    if (!was) {
      var who = now.designer ? " (" + picker.of(now.designer).name + ")" : "";
      return "+ " + item.name + " : " + factoriesText(now.factories, item.naval) + who;
    }
    if (!now.factories) return "⏹ " + itemOf(was.equipment).name + " arrêtée";
    var text = was.equipment !== now.equipment
      ? itemOf(was.equipment).name + " → " + item.name : item.name;
    var parts = [];
    if (was.factories !== now.factories) parts.push(was.factories + " → " + factoriesText(now.factories, item.naval));
    if ((was.designer || null) !== (now.designer || null)) {
      parts.push(now.designer ? "concepteur " + picker.of(now.designer).name : "sans concepteur");
    }
    return text + (parts.length ? " : " + parts.join(", ") : "");
  }

  /* What a focus changes, the designs it makes first: [{text, reason}]. */
  function changesAt(focusId) {
    var out = ctx.designs.changesAt(focusId);
    if (!(attached()[focusId] || []).length) return out;
    var researched = ctx.technologies.researchedThrough(focusId);
    var walk = running(focusId);
    walk.lines.forEach(function (entry) {
      if (!entry.here) return;
      out.push({
        text: describe(entry.now, entry.before),
        reason: lineWhy(entry.now, entry.before, focusId, researched)
      });
    });
    walk.stopped.forEach(function (entry) {
      out.push({ text: describe(entry.now, entry.before), reason: "" });
    });
    return out;
  }

  /* --- the column -------------------------------------------------------- */

  function renderCells() {
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var changes = changesAt(focusId);
      var reasons = changes.filter(function (c) { return c.reason; });
      count += changes.length;
      broken += reasons.length;
      var title = changes.length
        ? "Production à cette date :\n" + changes.map(function (c) {
            return c.text + (c.reason ? " ⚠ " + c.reason : "");
          }).join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir la production à cette date";
      lineEl.querySelector(".prod").innerHTML =
        '<button class="opener' + (changes.length ? " on" : "") + (reasons.length ? " broken" : "") +
        '" data-act="production" title="' + esc(title) + '">🔧' +
        (changes.length > 1 ? '<span class="n">' + changes.length + "</span>" : "") + "</button>";
    });

    var end = running(null), factories = 0, dockyards = 0;
    end.lines.forEach(function (entry) {
      if (itemOf(entry.now.equipment).naval) dockyards += entry.now.factories;
      else factories += entry.now.factories;
    });
    return { count: count, broken: broken, total: total(factories, dockyards) };
  }

  var model = {
    catalog: catalog,
    order: order,
    itemOf: itemOf,
    itemWhy: itemWhy,
    lineWhy: lineWhy,
    running: running,
    set: set,
    add: add,
    undo: undo,
    remove: remove,
    move: move,
    total: total,
    factoriesText: factoriesText,
    maxFactories: MAX_FACTORIES
  };
  var screen = Planner.productionScreen(ctx, model);

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".prod .opener");
    if (button) screen.open(button.closest(".line").dataset.focus);
  });

  return {
    /* Redraws the column, and the screen when it is open; returns what the
       plan's total says. */
    render: function () {
      var made = renderCells();
      screen.render();
      return made;
    },

    /* The production of a stored plan, {focus id: [line]}, every line given an
       id: a plan from before lines could change has none, and each of its
       lines is one of its own. */
    load: function (byFocus) {
      var production = {}, used = {}, n = 0;
      Object.keys(byFocus || {}).sort().forEach(function (focusId) {
        var lines = (byFocus[focusId] || []).filter(function (line) {
          return line && typeof line.equipment === "string";
        }).map(function (line) {
          var stored = {
            line: typeof line.line === "string" ? line.line : "",
            equipment: line.equipment,
            factories: Math.max(0, Math.min(MAX_FACTORIES, parseInt(line.factories, 10) || 0)),
            designer: line.designer || null
          };
          if (stored.line) used[stored.line] = true;
          return stored;
        });
        if (lines.length) production[focusId] = lines;
      });
      Object.keys(production).sort().forEach(function (focusId) {
        production[focusId].forEach(function (line) {
          while (!line.line) {
            var id = "l" + (++n);
            if (!used[id]) { line.line = id; used[id] = true; }
          }
        });
      });
      ctx.state.production = production;
    },

    /* The production as the plan stores it, {focus id: [line]}. */
    stored: function () {
      var byFocus = {};
      Object.keys(attached()).forEach(function (focusId) {
        var lines = attached()[focusId].map(function (line) {
          var stored = { line: line.line, equipment: line.equipment, factories: line.factories };
          if (line.designer) stored.designer = line.designer;
          return stored;
        });
        if (lines.length) byFocus[focusId] = lines;
      });
      return byFocus;
    },

    /* How many changes a focus carries, which removing it takes along. */
    changesOn: function (focusId) { return (attached()[focusId] || []).length; }
  };
};
