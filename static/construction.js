/* Construction: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.constructionPane(ctx)` once. A plan keeps, on each focus
 * that changes construction, a snapshot of every project it changes as the project stands from
 * its date (`ctx.state.construction`, {focus id: [{project, building, state, levels, factories}]}):
 * so many levels of a building in a state, with the civilian factories assigned to it. Snapshots
 * are walked down the plan like production lines, by `snapshots.js`.
 *
 * The column holds a 🏗️ on the focuses that change something, which opens the construction
 * screen (`construction_screen.js`) at that date; a faint one shows on the others when hovered.
 * Nothing is computed from a project: the plan keeps where the civilian factories go, not when
 * a building would be done.
 */

window.Planner.constructionPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var linesEl = document.querySelector("#lines");
  var MAX_FACTORIES = 15;
  var MAX_LEVELS = 20;
  var buildings = {};  // building id -> {id, name, icon, group, cost, max}
  var order = [];      // building ids, in page order
  var states = {};     // state id -> {id, name, category, infrastructure, slots, military, dockyards, civilian}
  var stateOrder = []; // state ids, in page order

  document.querySelectorAll("#cons-list .row").forEach(function (row) {
    var image = row.querySelector("img");
    buildings[row.dataset.id] = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: image ? image.getAttribute("src") : "",
      group: row.dataset.group,
      cost: row.dataset.cost,
      max: row.dataset.max
    };
    order.push(row.dataset.id);
  });

  document.querySelectorAll("#state-list .row").forEach(function (row) {
    var d = row.dataset;
    states[d.id] = {
      id: d.id,
      name: d.name,
      category: d.category,
      infrastructure: +d.infrastructure,
      slots: +d.slots,
      military: +d.military,
      dockyards: +d.dockyards,
      civilian: +d.civilian
    };
    stateOrder.push(d.id);
  });

  function attached() { return ctx.state.construction; }

  var walk = Planner.snapshots({
    key: "project",
    fields: ["building", "state", "levels", "factories"],
    prefix: "c",
    byId: true,
    attached: attached,
    plan: function () { return ctx.state.plan; }
  });

  /* A building or a state a lost catalog entry still names. */
  function buildingOf(id) {
    return buildings[id] || { id: id, name: id.replace(/_/g, " "), icon: "", group: "", cost: "", max: "" };
  }

  function stateOf(id) {
    return states[id] || { id: id, name: id, category: "", infrastructure: 0, slots: 0, military: 0, dockyards: 0, civilian: 0 };
  }

  /* The most levels a project of this building queues: the page's maximum when it is
     a plain number, the game's cap otherwise (`3-10, depending on terrain`). */
  function maxLevels(building) {
    return /^\d+$/.test(building.max) ? Math.min(MAX_LEVELS, parseInt(building.max, 10)) : MAX_LEVELS;
  }

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function factoriesText(n) { return plural(n, "usine civile", "usines civiles"); }

  function times(levels) { return levels > 1 ? " ×" + levels : ""; }

  /* What runs once `focusId` is done, or at the end of the plan when it is null:
     `projects`, each {now, before, born, here}, and `stopped`, each {now, before}. */
  function running(focusId) {
    var built = walk.running(focusId);
    return { projects: built.items, stopped: built.stopped };
  }

  /* --- editing ----------------------------------------------------------- */

  /* Changes a project from `focusId` on, what it changes carried down the plan. */
  function set(focusId, projectId, patch) {
    if (patch.factories) patch.factories = Math.max(1, Math.min(MAX_FACTORIES, patch.factories));
    if (patch.levels !== undefined) {
      var project = (running(focusId).projects.filter(function (e) { return e.now.project === projectId; })[0] || {}).now;
      var top = project ? maxLevels(buildingOf(project.building)) : MAX_LEVELS;
      patch.levels = Math.max(1, Math.min(top, patch.levels));
    }
    if (walk.set(focusId, projectId, patch)) ctx.edited();
  }

  /* Starts a project on `focusId`, all the factories the game lets it take; returns its id. */
  function add(focusId, buildingId, stateId) {
    var id = walk.add(focusId, { building: buildingId, state: stateId, levels: 1, factories: MAX_FACTORIES });
    ctx.edited();
    return id;
  }

  /* Takes this focus's change of a project back. */
  function undo(focusId, projectId) {
    walk.undo(focusId, projectId);
    ctx.edited();
  }

  /* Takes a project out of the plan, every snapshot of it. */
  function remove(projectId) {
    var others = walk.remove(projectId);
    if (others) ctx.say("Construction retirée, avec ses " + others + " modification(s) plus bas.", true);
    ctx.edited();
  }

  /* Moves a project just before `target`, or just after it when `after`. */
  function move(projectId, target, after) {
    if (walk.move(projectId, target, after)) ctx.edited();
  }

  /* --- what a focus changes, in words ---------------------------------------- */

  function describe(now, was) {
    var building = buildingOf(now.building);
    var where = " (" + stateOf(now.state).name + ")";
    if (!was) return "+ " + building.name + times(now.levels) + where + " : " + factoriesText(now.factories);
    if (!now.factories) return "⏹ " + building.name + " (" + stateOf(was.state).name + ") arrêtée";
    var parts = [];
    if (was.state !== now.state) parts.push(stateOf(was.state).name + " → " + stateOf(now.state).name);
    if (was.levels !== now.levels) parts.push("×" + was.levels + " → ×" + now.levels);
    if (was.factories !== now.factories) parts.push(was.factories + " → " + factoriesText(now.factories));
    return building.name + where + (parts.length ? " : " + parts.join(", ") : "");
  }

  /* What a focus changes, in words. */
  function changesAt(focusId) {
    if (!(attached()[focusId] || []).length) return [];
    var built = running(focusId);
    return built.projects.filter(function (e) { return e.here; })
      .concat(built.stopped)
      .map(function (e) { return describe(e.now, e.before); });
  }

  /* --- the column -------------------------------------------------------- */

  function renderCells() {
    var count = 0;
    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var changes = changesAt(focusId);
      count += changes.length;
      var title = changes.length
        ? "Construction à cette date :\n" + changes.join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir la construction à cette date";
      lineEl.querySelector(".cons").innerHTML =
        '<button class="opener' + (changes.length ? " on" : "") +
        '" data-act="construction" title="' + esc(title) + '">🏗️' +
        (changes.length > 1 ? '<span class="n">' + changes.length + "</span>" : "") + "</button>";
    });
    var assigned = running(null).projects.reduce(function (n, e) { return n + e.now.factories; }, 0);
    return { count: count, broken: 0, total: assigned ? factoriesText(assigned) + " en construction" : "" };
  }

  var model = {
    buildings: buildings,
    order: order,
    states: states,
    stateOrder: stateOrder,
    buildingOf: buildingOf,
    stateOf: stateOf,
    maxLevels: maxLevels,
    running: running,
    set: set,
    add: add,
    undo: undo,
    remove: remove,
    move: move,
    factoriesText: factoriesText,
    maxFactories: MAX_FACTORIES
  };
  var screen = Planner.constructionScreen(ctx, model);

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".cons .opener");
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

    /* The construction of a stored plan, {focus id: [project]}, what is not one dropped. */
    load: function (byFocus) {
      var construction = {};
      Object.keys(byFocus || {}).forEach(function (focusId) {
        var projects = (byFocus[focusId] || []).filter(function (p) {
          return p && typeof p.project === "string" && typeof p.building === "string" &&
                 typeof p.state === "string";
        }).map(function (p) {
          return {
            project: p.project,
            building: p.building,
            state: p.state,
            levels: Math.max(1, Math.min(MAX_LEVELS, parseInt(p.levels, 10) || 1)),
            factories: Math.max(0, Math.min(MAX_FACTORIES, parseInt(p.factories, 10) || 0))
          };
        });
        if (projects.length) construction[focusId] = projects;
      });
      ctx.state.construction = construction;
    },

    /* The construction as the plan stores it, {focus id: [project]}. */
    stored: function () {
      var byFocus = {};
      Object.keys(attached()).forEach(function (focusId) {
        var projects = attached()[focusId].map(walk.copy);
        if (projects.length) byFocus[focusId] = projects;
      });
      return byFocus;
    },

    /* How many changes a focus carries, which removing it takes along. */
    changesOn: function (focusId) { return (attached()[focusId] || []).length; }
  };
};
