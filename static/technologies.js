/* The technologies: the plan's column, and what it is made of.
 *
 * `app.js` owns the plan and calls `Planner.technologyPane(ctx)` once. What is edited here is
 * `ctx.state.technologies`, {focus id: [technology ids]}, and a technology takes the date of its
 * focus. The rules below live only here, as the server answers nothing about the order of
 * technologies.
 *
 * What Germany has from the beginning is the plan's **base**: the technologies the country page
 * lists for the start date the plan begins from (1936, or 1939 once the plan starts then), with
 * everything they need (`data-starting`, written by `parse-technologies`). They meet any
 * prerequisite without being planned, and planning one warns.
 *
 * The column holds a 🔬 on the focuses that research something, which opens the research screen
 * (`technology_screen.js`) at that date; a faint one shows on the others when hovered. A
 * technology can also be tagged there with the designer it is meant for (`ctx.state.designers`,
 * {technology id: staff id}), picked with `ctx.designers` (`Planner.designerPicker`): a note that
 * dates nothing, which goes with its technology and warns while the line does not meet the
 * designer's own focus requirements.
 */

window.Planner.technologyPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var taken = Planner.taken, unmet = Planner.unmet, clashes = Planner.clashes;
  var linesEl = document.querySelector("#lines");
  var picker = ctx.designers;
  var catalog = {};  // technology id -> {id, name, icon, domain, section, year, days, search, requires, excludes}
  var order = [];    // technology ids, in page order

  document.querySelectorAll("#tech-list .row").forEach(function (row) {
    catalog[row.dataset.id] = {
      id: row.dataset.id,
      name: row.querySelector(".nm").textContent,
      icon: row.dataset.icon || "",
      domain: row.dataset.domain,
      section: row.dataset.section,
      year: parseInt(row.dataset.year, 10) || null,
      days: parseInt(row.dataset.days, 10) || null,
      search: row.dataset.name,
      starting: (row.dataset.starting || "").split(" ").filter(Boolean).map(Number),
      requires: JSON.parse(row.dataset.requires || "[]"),
      excludes: JSON.parse(row.dataset.excludes || "[]")
    };
    order.push(row.dataset.id);
  });

  /* --- what a technology depends on --------------------------------------- */

  /* The country page's start dates, earliest first. */
  var startYears = order.reduce(function (years, id) {
    catalog[id].starting.forEach(function (year) {
      if (years.indexOf(year) === -1) years.push(year);
    });
    return years;
  }, []).sort();

  /* The start date whose base the plan begins with: the latest not after its
     start, or the earliest when it starts before all of them. */
  function baseYear() {
    var startYear = ctx.startYear();
    var before = startYears.filter(function (year) { return year <= startYear; });
    return before.length ? before[before.length - 1] : (startYears[0] || null);
  }

  /* What Germany has from the beginning, at the plan's start date. */
  function ownedIds() {
    var year = baseYear();
    return order.filter(function (id) { return catalog[id].starting.indexOf(year) !== -1; });
  }

  function attached() { return ctx.state.technologies; }
  function attachedTo(focusId) { return attached()[focusId] || []; }

  function allPlanned() {
    return Object.keys(attached()).reduce(function (all, focusId) {
      return all.concat(attached()[focusId]);
    }, []);
  }

  /* What is done by the end of a line, that line included. */
  function doneThrough(focusId, owned) {
    var ids = owned.slice();
    var lines = ctx.state.plan;
    lines.slice(0, lines.indexOf(focusId) + 1).forEach(function (id) {
      ids = ids.concat(attachedTo(id));
    });
    return taken(ids);
  }

  function nameOf(id) { return catalog[id] ? catalog[id].name : id.replace(/_/g, " "); }

  function names(ids) { return ids.map(nameOf).join(", "); }

  /* Why a technology cannot be researched with what `done` holds, in words; empty when it can. */
  function why(tech, done, planned) {
    var missing = unmet(tech, done).map(function (group) {
      return (group.length > 1 ? "l'une de " : "") + names(group);
    });
    var reasons = [];
    if (missing.length) reasons.push("Nécessite " + missing.join(", et "));
    if (clashes(tech, planned).length) reasons.push("Exclue par " + names(clashes(tech, planned)));
    return reasons.join(". ");
  }

  /* --- the designer a technology is meant for ----------------------------- */

  function designers() { return ctx.state.designers; }

  /* A tag does not outlive its technology. */
  function pruneDesigners() {
    var planned = taken(allPlanned());
    Object.keys(designers()).forEach(function (id) {
      if (!planned[id]) delete designers()[id];
    });
  }

  function designerOf(id) { return picker.of(designers()[id]); }

  /* Why a technology planned on `focusId` warns, with `done` what is researched
     by the end of that line and `owned` the base; empty when it does not. */
  function plannedWhy(id, focusId, done, planned, owned) {
    return [owned[id] ? "Déjà acquise de base (" + baseYear() + ")" : "",
            why(catalog[id], done, planned), picker.why(designerOf(id), focusId)]
      .filter(Boolean).join(". ");
  }

  /* --- the plan at one focus ---------------------------------------------- */

  /* Where everything stands at `focusId`: `owned`, what the plan starts with;
     `before`, what is researched before it; `through`, with what it researches
     too; `planned`, everything the plan researches; `lineOf`, the focus each
     planned technology is on. */
  function at(focusId) {
    var plan = ctx.state.plan;
    var owned = ownedIds();
    var lineOf = Object.create(null);
    plan.forEach(function (id) {
      attachedTo(id).forEach(function (techId) { lineOf[techId] = id; });
    });
    var before = taken(owned);
    plan.slice(0, plan.indexOf(focusId)).forEach(function (id) {
      attachedTo(id).forEach(function (techId) { before[techId] = true; });
    });
    var through = Object.assign(Object.create(null), before);
    attachedTo(focusId).forEach(function (techId) { through[techId] = true; });
    return {
      owned: taken(owned),
      before: before,
      through: through,
      planned: taken(allPlanned()),
      lineOf: lineOf
    };
  }

  /* Researches a technology on `focusId`, moving it there if another focus had
     it, or takes it back if that focus already had it; returns the focus it was
     on, or null. */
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

  /* Fills the technology cell of every line; says how many there are. */
  function renderCells(owned) {
    var planned = taken(allPlanned());
    var base = taken(owned);
    var done = taken(owned);
    var count = 0, broken = 0;

    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var ids = attachedTo(focusId).filter(function (id) { return catalog[id]; });
      ids.forEach(function (id) { done[id] = true; });
      var items = ids.map(function (id) {
        var designer = designerOf(id);
        return {
          text: catalog[id].name + (designer ? " (" + designer.name + ")" : ""),
          reason: plannedWhy(id, focusId, done, planned, base)
        };
      });
      var warned = items.filter(function (item) { return item.reason; }).length;
      count += items.length;
      broken += warned;
      var title = items.length
        ? "Recherche à cette date :\n" + items.map(function (item) {
            return item.text + (item.reason ? " ⚠ " + item.reason : "");
          }).join("\n") + "\n(cliquer pour ouvrir)"
        : "Ouvrir la recherche à cette date";
      lineEl.querySelector(".techs").innerHTML =
        '<button class="opener' + (items.length ? " on" : "") + (warned ? " broken" : "") +
        '" data-act="research" title="' + esc(title) + '">🔬' +
        (items.length > 1 ? '<span class="n">' + items.length + "</span>" : "") + "</button>";
    });

    return { count: count, broken: broken };
  }

  var model = {
    catalog: catalog,
    order: order,
    at: at,
    why: why,
    plannedWhy: plannedWhy,
    baseYear: baseYear,
    toggle: toggle,
    designerOf: designerOf,
    /* Tags a technology with a designer, or untags it when `designerId` is null. */
    tag: function (id, designerId) {
      if (designerId) designers()[id] = designerId; else delete designers()[id];
    }
  };
  var screen = Planner.technologyScreen(ctx, model);

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".techs .opener");
    if (button) screen.open(button.closest(".line").dataset.focus);
  });

  return {
    /* Redraws the column, and the screen when it is open; returns what the
       plan's total says. */
    render: function () {
      var owned = ownedIds();
      pruneDesigners();
      var researched = renderCells(owned);
      screen.render();
      return researched;
    },

    /* The ids researched by the end of a line, that line included, with what
       the plan counts as owned from the start. */
    researchedThrough: function (focusId) {
      return focusId === null ? taken(ownedIds()) : doneThrough(focusId, ownedIds());
    },

    /* A technology's name, or its id when the catalog has lost it. */
    nameOf: nameOf
  };
};
