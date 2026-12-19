/* Designs: tanks, aircraft and ships, what they are made of, what they cost, and why one warns.
 *
 * `app.js` calls `Planner.designPane(ctx)` once and hands the result to production as
 * `ctx.designs`. A plan keeps, on each focus, the designs made on it (`ctx.state.designs`,
 * {focus id: [{design, kind, name, chassis, modules, engine_level, armor_level}]}), `kind` left
 * out for a tank, `aircraft` for an aircraft, whose `chassis` is its airframe, and `ship` for a
 * ship, whose `chassis` is its hull, `modules` keyed by slot. A design takes the date of its focus: its frame, modules and upgrade levels must be
 * researched by then (planned on that line or an earlier one, or owned from the start:
 * `ctx.technologies`), or it warns. A production line builds it under the id `design:<id>`, from
 * its focus on.
 *
 * What differs between the three designers (slots, fit rules, upgrades, cost) is in
 * `design_kinds.js`. Nothing here checks a design against the game beyond what fits where.
 */

window.Planner.designPane = function (ctx) {
  "use strict";

  var PREFIX = "design:";
  var MAX_LEVEL = 20;

  function attached() { return ctx.state.designs; }

  /* --- the rules ----------------------------------------------------------- */

  function met(requires, researched) {
    return (requires || []).every(function (group) {
      return group.some(function (id) { return researched[id]; });
    });
  }

  function researchWhy(requires, researched) {
    var missing = (requires || []).filter(function (group) {
      return !group.some(function (id) { return researched[id]; });
    }).map(function (group) {
      return group.map(ctx.technologies.nameOf).join(" ou ");
    });
    return missing.length ? "Nécessite " + missing.join(", ") : "";
  }

  var kinds = Planner.designKinds({ met: met, researchWhy: researchWhy });

  function kindOf(design) { return kinds[design.kind] || kinds.tank; }

  function slotOf(design, key) {
    return kindOf(design).slots(design).filter(function (s) { return s.key === key; })[0] || null;
  }

  /* --- finding a design ---------------------------------------------------- */

  /* Every design, with the focus it is made on, in plan order; only those of `kind` if given. */
  function all(kind) {
    var out = [];
    ctx.state.plan.forEach(function (focusId) {
      (attached()[focusId] || []).forEach(function (design) {
        if (!kind || kindOf(design).name === kind) out.push({ design: design, focusId: focusId });
      });
    });
    return out;
  }

  function find(designId) {
    return all().filter(function (e) { return e.design.design === designId; })[0] || null;
  }

  function chassisOf(design) { return kindOf(design).frameOf(design); }

  function moduleOf(design, id) { return kindOf(design).moduleOf(id); }

  function nameOf(design) { return (design.name || "").trim() || chassisOf(design).name; }

  /* Why a module cannot go in a slot of a design at its date; empty when it can. */
  function moduleWhy(module, key, design, researched) {
    var kind = kindOf(design);
    var slot = slotOf(design, key);
    if (!kind.moduleById[module.id]) return "Module absent de ce catalogue";
    if (!slot) return "Emplacement absent de " + kind.thisFrame;
    if (!kind.takes(module, slot)) return "Pas pour cet emplacement";
    return kind.repeatWhy(module, key, design) || kind.fitWhy(module, key, design) ||
      researchWhy(module.requires, researched);
  }

  /* Why a design warns at its date: [text]. */
  function reasons(design, focusId) {
    var researched = ctx.technologies.researchedThrough(focusId);
    var kind = kindOf(design);
    var out = [];
    if (!kind.frameById[design.chassis]) out.push(kind.frameNoun + " absent(e) de ce catalogue");
    else {
      var why = researchWhy(chassisOf(design).requires, researched);
      if (why) out.push(kind.frameNoun + " pas encore recherché(e) : " + why.replace(/^Nécessite /, ""));
    }
    Object.keys(design.modules).forEach(function (key) {
      var module = moduleOf(design, design.modules[key]);
      var why = moduleWhy(module, key, design, researched);
      if (why) out.push(module.name + " : " + why);
    });
    return out.concat(kind.extraReasons(design, researched));
  }

  function costOf(design) { return kindOf(design).cost(design); }

  function costText(design) { return costOf(design).toFixed(2); }

  /* --- editing ------------------------------------------------------------- */

  function nextId(letter) {
    var top = 0;
    var pattern = new RegExp("^" + letter + "(\\d+)$");
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (design) {
        var n = pattern.exec(design.design);
        if (n) top = Math.max(top, parseInt(n[1], 10));
      });
    });
    return letter + (top + 1);
  }

  /* Makes a design of `kindName` on `focusId`, on the first frame researched by then; returns
     its id. */
  function add(focusId, kindName) {
    var kind = kinds[kindName] || kinds.tank;
    var researched = ctx.technologies.researchedThrough(focusId);
    var frame = kind.frames.filter(function (f) { return met(f.requires, researched) && !f.special_project; })[0] ||
      kind.frames[0];
    if (!frame) return null;
    var design = { design: nextId(kind.letter), name: "", chassis: frame.id, modules: {}, engine_level: 0, armor_level: 0 };
    if (kind.name !== "tank") design.kind = kind.name;
    kind.refit(design, researched);
    attached()[focusId] = (attached()[focusId] || []).concat([design]);
    ctx.edited();
    return design.design;
  }

  /* Changes a design: its `name`, `chassis`, `engine_level` or `armor_level`. */
  function set(designId, patch) {
    var found = find(designId);
    if (!found) return;
    var design = found.design;
    Object.keys(patch).forEach(function (k) { design[k] = patch[k]; });
    ["engine_level", "armor_level"].forEach(function (k) {
      design[k] = Math.max(0, Math.min(MAX_LEVEL, parseInt(design[k], 10) || 0));
    });
    if (patch.chassis) kindOf(design).refit(design, ctx.technologies.researchedThrough(found.focusId));
    ctx.edited();
  }

  /* Puts a module in a slot, or empties it when `moduleId` is null. */
  function setModule(designId, key, moduleId) {
    var found = find(designId);
    if (!found) return;
    if (moduleId) found.design.modules[key] = moduleId; else delete found.design.modules[key];
    var said = kindOf(found.design).afterModule(found.design, key);
    if (said) ctx.say(said, true);
    ctx.edited();
  }

  /* How many production snapshots build a design. */
  function linesBuilding(designId) {
    var n = 0;
    Object.keys(ctx.state.production).forEach(function (focusId) {
      ctx.state.production[focusId].forEach(function (line) { if (line.equipment === PREFIX + designId) n++; });
    });
    return n;
  }

  function remove(designId) {
    var found = find(designId);
    if (!found) return;
    var list = attached()[found.focusId].filter(function (d) { return d.design !== designId; });
    if (list.length) attached()[found.focusId] = list; else delete attached()[found.focusId];
    var lines = linesBuilding(designId);
    if (lines) ctx.say("Conception supprimée : " + lines + " ligne(s) de production la nomment encore.", false);
    ctx.edited();
  }

  /* --- what production sees ------------------------------------------------ */

  /* A design as an item a production line builds; null for an id that is not a design's. */
  function item(equipmentId) {
    if (equipmentId.indexOf(PREFIX) !== 0) return null;
    var designId = equipmentId.slice(PREFIX.length);
    var found = find(designId);
    if (!found) {
      var lost = kinds[{ a: "aircraft", s: "ship" }[designId.charAt(0)]] || kinds.tank;
      return { id: equipmentId, name: "Conception supprimée", icon: "", technology: null,
               domain: lost.domain, cost: "", naval: lost.naval, design: designId };
    }
    return {
      id: equipmentId,
      name: nameOf(found.design),
      icon: chassisOf(found.design).icon,
      technology: null,
      domain: kindOf(found.design).domain,
      cost: costText(found.design),
      naval: kindOf(found.design).naval,
      design: designId
    };
  }

  /* Why a line cannot build a design at `focusId` yet; empty when it can. */
  function buildWhy(designId, focusId) {
    var found = find(designId);
    if (!found) return "Cette conception n'existe plus";
    var plan = ctx.state.plan;
    if (plan.indexOf(found.focusId) > plan.indexOf(focusId)) {
      return "Conception faite plus tard (ligne " + (plan.indexOf(found.focusId) + 1) + ")";
    }
    return "";
  }

  /* What a focus does to the designs, for its 🔧: [{text, reason}]. */
  function changesAt(focusId) {
    return (attached()[focusId] || []).map(function (design) {
      return {
        text: "Conception : " + nameOf(design) + " (coût " + costText(design) + ")",
        reason: reasons(design, focusId).join(". ")
      };
    });
  }

  /* One stored design, kept to what a design of its kind is made of; null if it is none. */
  function loaded(d) {
    if (!d || typeof d.design !== "string" || typeof d.chassis !== "string") return null;
    var kind = kindOf(d);
    var modules = {};
    Object.keys(d.modules || {}).forEach(function (key) {
      if (kind.keys.indexOf(key) !== -1 && typeof d.modules[key] === "string") modules[key] = d.modules[key];
    });
    var design = {
      design: d.design,
      name: typeof d.name === "string" ? d.name : "",
      chassis: d.chassis,
      modules: modules,
      engine_level: Math.max(0, Math.min(MAX_LEVEL, parseInt(d.engine_level, 10) || 0)),
      armor_level: Math.max(0, Math.min(MAX_LEVEL, parseInt(d.armor_level, 10) || 0))
    };
    if (kind.name !== "tank") design.kind = kind.name;
    return design;
  }

  var model = {
    PREFIX: PREFIX,
    MAX_LEVEL: MAX_LEVEL,
    kinds: kinds,
    kindOf: kindOf,
    all: all,
    find: find,
    chassisOf: chassisOf,
    moduleOf: moduleOf,
    nameOf: nameOf,
    met: met,
    researchWhy: researchWhy,
    moduleWhy: moduleWhy,
    reasons: reasons,
    costOf: costOf,
    costText: costText,
    add: add,
    set: set,
    setModule: setModule,
    remove: remove,
    linesBuilding: linesBuilding
  };
  var screen = Planner.designScreen(ctx, model);

  return {
    model: model,
    item: item,
    buildWhy: buildWhy,
    changesAt: changesAt,
    all: all,
    find: find,
    nameOf: nameOf,
    costText: costText,
    reasons: reasons,
    chassisOf: chassisOf,
    /* The designer a production tab offers designs of: `tank`, `aircraft`, `ship`, or null. */
    kindForTab: function (tab) { return { armor: "tank", air: "aircraft", naval: "ship" }[tab] || null; },
    /* The word for a design of `kind`: char, avion, navire. */
    nounOf: function (kind) { return (kinds[kind] || kinds.tank).noun; },
    /* Makes a design of `kind` on `focusId` and opens it. */
    create: function (focusId, kind) {
      var id = add(focusId, kind);
      if (id) screen.open(id);
    },
    open: function (designId) { screen.open(designId); },
    remove: remove,

    /* Redraws the design screen when it is open. */
    render: function () { screen.render(); },

    /* The designs of a stored plan, {focus id: [design]}. */
    load: function (byFocus) {
      var designs = {};
      Object.keys(byFocus || {}).forEach(function (focusId) {
        var list = (byFocus[focusId] || []).map(loaded).filter(Boolean);
        if (list.length) designs[focusId] = list;
      });
      ctx.state.designs = designs;
    },

    /* The designs as the plan stores them. */
    stored: function () { return ctx.state.designs; },

    /* How many designs a focus carries, which removing it takes along. */
    changesOn: function (focusId) { return (attached()[focusId] || []).length; }
  };
};
