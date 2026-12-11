/* Production: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.productionPane(ctx)` once. A plan keeps, on each focus
 * that changes production, a snapshot of every line it changes as the line stands from its date
 * (`ctx.state.production`, {focus id: [{line, equipment, factories, designer}]}): the first
 * snapshot of a line down the plan starts it, each later one replaces it, and one with no factory
 * stops it. So what runs at a focus is a walk down the plan to it (`running`), made here and in
 * `src/domain/production_change.rs`, the server's copy for the exported file and its text:
 * change the rule in one and change it in the other.
 *
 * The column holds a 🔧 on the focuses that change something, which opens the production screen
 * (`production_screen.js`) at that date; a faint one shows on the others when hovered. An item
 * can be produced on a line once the technology unlocking it is researched by then (planned on
 * that line or an earlier one, or counted as owned from the start: `ctx.technologies`).
 */

window.Planner.productionPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var linesEl = document.querySelector("#lines");
  var picker = ctx.designers;
  var MAX_FACTORIES = 500;
  var FIELDS = ["equipment", "factories", "designer"];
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

  /* An item a lost catalog entry still names. */
  function itemOf(id) {
    return catalog[id] ||
      { id: id, name: id.replace(/_/g, " "), icon: "", technology: null, domain: "", cost: "", naval: false };
  }

  /* Why an item cannot be produced at a focus yet, in words; empty when it can. */
  function itemWhy(item, researched) {
    if (!item.technology || researched[item.technology]) return "";
    return "Nécessite " + ctx.technologies.nameOf(item.technology);
  }

  function copy(line) {
    return { line: line.line, equipment: line.equipment, factories: line.factories, designer: line.designer || null };
  }

  function same(a, b) {
    return !!a && !!b && FIELDS.every(function (f) { return (a[f] || null) === (b[f] || null); });
  }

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

  /* --- the walk down the plan ------------------------------------------------ */

  /* What runs once `focusId` is done, or at the end of the plan when it is null:
     `lines`, the lines running, in the order they started, each
     {now, before, born, here}; `stopped`, the lines this focus stops, each
     {now, before}. `before` is the line just before this focus (null when it
     starts here), `born` the focus that started it, `here` whether this focus
     changes it. */
  function running(focusId) {
    var state = {}, born = {}, first = [];
    var plan = ctx.state.plan;
    var last = focusId === null ? plan.length - 1 : plan.indexOf(focusId);
    var result = { lines: [], stopped: [] };
    for (var i = 0; i <= last; i++) {
      var id = plan[i];
      var here = i === last && focusId !== null;
      var before = here ? copyAll(state) : null;
      (attached()[id] || []).forEach(function (line) {
        var was = state[line.line] || null;
        if (same(was, line) || (!was && !line.factories)) return;
        if (!line.factories) {
          delete state[line.line];
          if (here) result.stopped.push({ now: copy(line), before: was });
          return;
        }
        if (!was) {
          born[line.line] = id;
          if (first.indexOf(line.line) === -1) first.push(line.line);
        }
        state[line.line] = copy(line);
      });
      if (here) result.before = before;
    }
    first.forEach(function (lineId) {
      if (!state[lineId]) return;
      var before = result.before ? result.before[lineId] || null : null;
      result.lines.push({
        now: state[lineId],
        before: before,
        born: born[lineId],
        here: focusId !== null && !same(before, state[lineId])
      });
    });
    return result;
  }

  function copyAll(state) {
    var out = {};
    Object.keys(state).forEach(function (k) { out[k] = copy(state[k]); });
    return out;
  }

  /* The line as it stands just before `focusId`, or null if it is not running then. */
  function before(focusId, lineId) {
    var plan = ctx.state.plan, was = null;
    for (var i = 0; i < plan.indexOf(focusId); i++) {
      (attached()[plan[i]] || []).forEach(function (line) {
        if (line.line === lineId) was = line.factories ? copy(line) : null;
      });
    }
    return was;
  }

  /* Drops the snapshots that change nothing, which an edit further up can leave. */
  function prune() {
    var state = {};
    ctx.state.plan.forEach(function (focusId) {
      var kept = (attached()[focusId] || []).filter(function (line) {
        var was = state[line.line] || null;
        if (same(was, line) || (!was && !line.factories)) return false;
        if (line.factories) state[line.line] = copy(line); else delete state[line.line];
        return true;
      });
      if (kept.length) attached()[focusId] = kept; else delete attached()[focusId];
    });
  }

  /* --- editing ----------------------------------------------------------- */

  function entryAt(focusId, lineId) {
    return (attached()[focusId] || []).filter(function (line) { return line.line === lineId; })[0] || null;
  }

  /* Changes a line from `focusId` on. What the edit changes is carried down to
     the later snapshots that still held the old value, so a later change of
     factories does not undo an item switched here. */
  function set(focusId, lineId, patch) {
    var was = before(focusId, lineId);
    var current = entryAt(focusId, lineId) || was;
    if (!current) return;
    var next = copy(current);
    Object.keys(patch).forEach(function (f) { next[f] = patch[f]; });
    if (next.factories) next.factories = Math.max(0, Math.min(MAX_FACTORIES, next.factories));

    var list = (attached()[focusId] || []).filter(function (line) { return line.line !== lineId; });
    if (!same(next, was)) list.push(next);
    attached()[focusId] = list;
    carry(focusId, lineId, current, next);
    prune();
    ctx.edited();
  }

  function carry(focusId, lineId, from, to) {
    var plan = ctx.state.plan;
    FIELDS.forEach(function (f) {
      if ((from[f] || null) === (to[f] || null)) return;
      // A stop is not a number of factories to hand down.
      if (f === "factories" && (!from.factories || !to.factories)) return;
      for (var i = plan.indexOf(focusId) + 1; i < plan.length; i++) {
        var later = entryAt(plan[i], lineId);
        if (!later) continue;
        if ((later[f] || null) !== (from[f] || null)) break;
        later[f] = to[f];
      }
    });
  }

  function nextLineId() {
    var top = 0;
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (line) {
        var n = /^l(\d+)$/.exec(line.line);
        if (n) top = Math.max(top, parseInt(n[1], 10));
      });
    });
    return "l" + (top + 1);
  }

  /* Starts a line on `focusId`; returns its id. */
  function add(focusId, equipment) {
    var id = nextLineId();
    attached()[focusId] = (attached()[focusId] || []).concat([
      { line: id, equipment: equipment, factories: 1, designer: null }
    ]);
    ctx.edited();
    return id;
  }

  /* Takes this focus's change of a line back. */
  function undo(focusId, lineId) {
    attached()[focusId] = (attached()[focusId] || []).filter(function (line) { return line.line !== lineId; });
    if (!attached()[focusId].length) delete attached()[focusId];
    prune();
    ctx.edited();
  }

  /* Takes a line out of the plan, every snapshot of it; says how many focuses
     further down had changed it. */
  function remove(lineId) {
    var others = 0;
    Object.keys(attached()).forEach(function (focusId) {
      var kept = attached()[focusId].filter(function (line) { return line.line !== lineId; });
      others += attached()[focusId].length - kept.length;
      if (kept.length) attached()[focusId] = kept; else delete attached()[focusId];
    });
    if (others > 1) ctx.say("Ligne retirée, avec ses " + (others - 1) + " modification(s) plus bas.", true);
    ctx.edited();
  }

  /* --- what a focus changes, in words ---------------------------------------- */

  /* Why a line set or changed at `focusId` warns; empty when it does not. */
  function lineWhy(line, was, focusId, researched) {
    var reasons = [];
    if (!was || was.equipment !== line.equipment) reasons.push(itemWhy(itemOf(line.equipment), researched));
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

  /* What a focus changes: [{text, reason}]. */
  function changesAt(focusId) {
    if (!(attached()[focusId] || []).length) return [];
    var researched = ctx.technologies.researchedThrough(focusId);
    var walk = running(focusId);
    var out = [];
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
