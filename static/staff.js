/* The staff: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.staffPane(ctx)` once. What is edited here is
 * `ctx.state.staff`, {focus id: [staff ids]}: a member is hired with a focus, takes its date,
 * and fills the post of the table it is listed in. A member's requirements are focuses, and
 * these rules live only here. The designers are not staff: `technologies.js` has them.
 *
 * The column holds a 🎖️ on the focuses that hire someone, which opens the recruitment screen
 * (`staff_screen.js`) at that date; a faint one shows on the others when hovered.
 */

window.Planner.staffPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var taken = Planner.taken, unmet = Planner.unmet, clashes = Planner.clashes;
  var linesEl = document.querySelector("#lines");
  var catalog = {};  // staff id -> {id, name, icon, post, search, requires, excludes}
  var order = [];    // staff ids, in page order

  document.querySelectorAll("#staff-list .row").forEach(function (row) {
    catalog[row.dataset.id] = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: row.dataset.icon || "",
      post: row.dataset.post,
      search: row.dataset.name,
      requires: JSON.parse(row.dataset.requires || "[]"),
      excludes: JSON.parse(row.dataset.excludes || "[]")
    };
    order.push(row.dataset.id);
  });

  /* --- what a member depends on ------------------------------------------- */

  /* Many requirements run through branches the focus catalog does not carry:
     they are named after their id, as nothing else names them. */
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

  /* Why a member cannot be hired once `done` is, in words; empty when it can. */
  function why(member, done, planned) {
    var missing = unmet(member, done).map(function (group) {
      return (group.length > 1 ? "l'un de " : "") + names(group);
    });
    var reasons = [];
    if (missing.length) reasons.push("Nécessite le focus " + missing.join(", et "));
    var against = clashes(member, planned);
    if (against.length) reasons.push("Exclu par " + names(against));
    return reasons.join(". ");
  }

  /* The date of the line where the last requirement is met: each group by its
     earliest planned focus, the member by the latest of those. Null when
     nothing is required, or when the plan never meets it. */
  function hirableOn(member, planned) {
    if (why(member, planned, planned)) return null;
    var plan = ctx.state.plan;
    var last = -1;
    member.requires.forEach(function (group) {
      var first = Math.min.apply(null, group.map(function (id) {
        var at = plan.indexOf(id);
        return at === -1 ? Infinity : at;
      }));
      if (first !== Infinity && first > last) last = first;
    });
    return last === -1 ? null : ctx.dateOf(plan[last]);
  }

  function attached() { return ctx.state.staff; }
  function attachedTo(focusId) { return attached()[focusId] || []; }

  /* --- the plan at one focus ---------------------------------------------- */

  /* Where everything stands at `focusId`: `lineOf`, the focus each hired member
     is on; `before`, who is hired on an earlier line; `done`, the focuses done by
     the end of this line; `planned`, every focus of the plan. */
  function at(focusId) {
    var plan = ctx.state.plan;
    var lineOf = Object.create(null);
    var before = Object.create(null);
    var index = plan.indexOf(focusId);
    plan.forEach(function (id, i) {
      attachedTo(id).forEach(function (memberId) {
        lineOf[memberId] = id;
        if (i < index) before[memberId] = true;
      });
    });
    return { lineOf: lineOf, before: before, done: doneThrough(focusId), planned: taken(plan) };
  }

  /* Why a member hired on `focusId` warns; empty when it does not. */
  function hiredWhy(id, focusId) {
    return why(catalog[id], doneThrough(focusId), taken(ctx.state.plan));
  }

  /* Hires a member on `focusId`, moving them there if another focus had them,
     or lets them go if that focus already had them; returns the focus they
     were on, or null. */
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

  /* Fills the staff cell of every line; says how many there are. */
  function renderCells() {
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var items = attachedTo(focusId).filter(function (id) { return catalog[id]; }).map(function (id) {
        return { text: catalog[id].name + " (" + catalog[id].post + ")", reason: hiredWhy(id, focusId) };
      });
      var warned = items.filter(function (item) { return item.reason; }).length;
      count += items.length;
      broken += warned;
      var title = items.length
        ? "Recrute à cette date :\n" + items.map(function (item) {
            return item.text + (item.reason ? " ⚠ " + item.reason : "");
          }).join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir le recrutement à cette date";
      lineEl.querySelector(".staff").innerHTML =
        '<button class="opener' + (items.length ? " on" : "") + (warned ? " broken" : "") +
        '" data-act="recruit" title="' + esc(title) + '">🎖️' +
        (items.length > 1 ? '<span class="n">' + items.length + "</span>" : "") + "</button>";
    });
    return { count: count, broken: broken };
  }

  var screen = Planner.staffScreen(ctx, {
    catalog: catalog,
    order: order,
    at: at,
    why: why,
    hiredWhy: hiredWhy,
    hirableOn: hirableOn,
    toggle: toggle
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".staff .opener");
    if (button) screen.open(button.closest(".line").dataset.focus);
  });

  return {
    /* Redraws the column, and the screen when it is open; returns what the
       plan's total says. */
    render: function () {
      var hired = renderCells();
      screen.render();
      return hired;
    }
  };
};
