/* Events and decisions: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.eventPane(ctx)` once. What is edited here is
 * `ctx.state.events`, {focus id: [event or decision ids]}, what is meant to fire or be taken
 * from the focus's date, and `ctx.state.eventOptions`, {event id: option}, the place from 0 of
 * the option an event is meant to take: one is planned once, so the option is keyed by it, and
 * goes when it does.
 *
 * What an entry needs is focuses (the one that fires an event, or that a decision names): on a
 * line, it is available once each group is met by a focus on that line or an earlier one,
 * otherwise it warns, but it can still be planned. These rules live only here.
 *
 * The column holds a 📰 on the focuses that plan an event or a decision, which opens the event
 * screen (`event_screen.js`) at that date; a faint one shows on the others when hovered.
 */

window.Planner.eventPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var taken = Planner.taken, unmet = Planner.unmet;
  var linesEl = document.querySelector("#lines");
  var catalog = {};  // id -> {id, name, icon, kind, section, cost, options, requires, search}
  var order = [];    // ids, in page order

  document.querySelectorAll("#event-list .row").forEach(function (row) {
    catalog[row.dataset.id] = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: row.dataset.icon || "",
      kind: row.dataset.kind,
      section: row.dataset.section,
      cost: row.dataset.cost || "",
      options: JSON.parse(row.dataset.options || "[]"),
      requires: JSON.parse(row.dataset.requires || "[]"),
      search: row.dataset.name
    };
    order.push(row.dataset.id);
  });

  function attached() { return ctx.state.events; }
  function attachedTo(focusId) { return attached()[focusId] || []; }
  function options() { return ctx.state.eventOptions; }

  /* An entry a lost catalog entry still names. */
  function entryOf(id) {
    return catalog[id] ||
      { id: id, name: id.replace(/_/g, " "), icon: "", kind: "event", section: "", cost: "",
        options: [], requires: [], search: "" };
  }

  function names(ids) {
    return ids.map(function (id) {
      return ctx.focusName(id) || id.replace(/_/g, " ");
    }).join(", ");
  }

  /* The focuses done by the end of a line, that line included. */
  function doneThrough(focusId) {
    var plan = ctx.state.plan;
    return taken(plan.slice(0, plan.indexOf(focusId) + 1));
  }

  /* Why an entry cannot come yet once `done` is, in words; empty when it can. */
  function why(entry, done) {
    var missing = unmet(entry, done).map(function (group) {
      return (group.length > 1 ? "l'un de " : "") + names(group);
    });
    if (!missing.length) return "";
    return (entry.kind === "decision" ? "Nécessite le focus " : "Déclenché par le focus ") +
      missing.join(", et ");
  }

  /* The date of the line where the last group is met; null when nothing is required or the
     plan never meets it. */
  function availableOn(entry) {
    var plan = ctx.state.plan;
    if (why(entry, taken(plan))) return null;
    var last = -1;
    entry.requires.forEach(function (group) {
      var first = Math.min.apply(null, group.map(function (id) {
        var at = plan.indexOf(id);
        return at === -1 ? Infinity : at;
      }));
      if (first !== Infinity && first > last) last = first;
    });
    return last === -1 ? null : ctx.dateOf(plan[last]);
  }

  function allPlanned() {
    return Object.keys(attached()).reduce(function (all, focusId) {
      return all.concat(attached()[focusId]);
    }, []);
  }

  /* An option goes with its event, and when the event no longer has it; one of an event
     this catalog does not have is kept, as the event is. */
  function pruneOptions() {
    var planned = taken(allPlanned());
    Object.keys(options()).forEach(function (id) {
      var place = options()[id];
      var lost = catalog[id] && !(place >= 0 && place < catalog[id].options.length);
      if (!planned[id] || lost) delete options()[id];
    });
  }

  /* The option an event is meant to take, as its words; null when none is chosen. */
  function chosen(id) {
    var place = options()[id];
    return place === undefined ? null : entryOf(id).options[place];
  }

  /* --- the plan at one focus ---------------------------------------------- */

  /* Where everything stands at `focusId`: `lineOf`, the focus each planned entry is on;
     `done`, the focuses done by the end of this line. */
  function at(focusId) {
    var lineOf = Object.create(null);
    ctx.state.plan.forEach(function (id) {
      attachedTo(id).forEach(function (entryId) { lineOf[entryId] = id; });
    });
    return { lineOf: lineOf, done: doneThrough(focusId) };
  }

  /* Plans an entry on `focusId`, moving it there if another focus had it, or takes it back if
     that focus already had it; returns the focus it was on, or null. */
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

  /* Chooses the option an event takes, or clears it when it was already the one. */
  function choose(id, place) {
    if (options()[id] === place) delete options()[id]; else options()[id] = place;
    ctx.edited();
  }

  /* --- the column -------------------------------------------------------- */

  /* Fills the event cell of every line; says how many there are. */
  function renderCells() {
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var done = doneThrough(focusId);
      var items = attachedTo(focusId).map(function (id) {
        var entry = entryOf(id);
        var option = chosen(id);
        return {
          text: entry.name + (entry.kind === "decision" ? " (décision)" : "") + (option ? " → " + option : ""),
          reason: why(entry, done)
        };
      });
      var warned = items.filter(function (item) { return item.reason; }).length;
      count += items.length;
      broken += warned;
      var title = items.length
        ? "Événements et décisions à cette date :\n" + items.map(function (item) {
            return item.text + (item.reason ? " ⚠ " + item.reason : "");
          }).join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir les événements et décisions à cette date";
      lineEl.querySelector(".events").innerHTML =
        '<button class="opener' + (items.length ? " on" : "") + (warned ? " broken" : "") +
        '" data-act="events" title="' + esc(title) + '">📰' +
        (items.length > 1 ? '<span class="n">' + items.length + "</span>" : "") + "</button>";
    });
    return { count: count, broken: broken };
  }

  var screen = Planner.eventScreen(ctx, {
    catalog: catalog,
    order: order,
    at: at,
    why: why,
    availableOn: availableOn,
    chosen: chosen,
    toggle: toggle,
    choose: choose
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".events .opener");
    if (button) screen.open(button.closest(".line").dataset.focus);
  });

  return {
    /* Redraws the column, and the screen when it is open; returns what the plan's total
       says. */
    render: function () {
      pruneOptions();
      var planned = renderCells();
      screen.render();
      return planned;
    }
  };
};
