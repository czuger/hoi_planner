/* Tank designs: what they are made of, what they cost, and why one warns.
 *
 * `app.js` calls `Planner.designPane(ctx)` once and hands the result to production as
 * `ctx.designs`. A plan keeps, on each focus, the tank designs made on it
 * (`ctx.state.designs`, {focus id: [{design, name, chassis, modules, engine_level,
 * armor_level}]}), `modules` keyed by slot. A design takes the date of its focus: its chassis,
 * modules and upgrade levels must be researched by then (planned on that line or an earlier one,
 * or owned from the start: `ctx.technologies`), or it warns. A production line builds it under
 * the id `design:<id>`, from its focus on.
 *
 * The cost is the chassis's, plus each module's and each upgrade level's, changed by the
 * modules' percents: the same sum as `TankDesigner::cost` in `src/domain/tank_designer.rs`,
 * which the exported file and its text are written from. Change one and change the other.
 *
 * The designer itself, chassis, modules and upgrades, is the JSON of the hidden
 * `#tank-designer`. Nothing here checks a design against the game beyond what fits where.
 */

window.Planner.designPane = function (ctx) {
  "use strict";

  var PREFIX = "design:";
  var MAX_LEVEL = 20;
  var SIZES = ["Small", "Medium", "Heavy", "Super-Heavy"];
  var KINDS = {
    "Light": "léger", "Medium": "moyen", "Heavy": "lourd", "Super-Heavy": "super-lourd",
    "Modern": "moderne", "Amphibious": "amphibie"
  };
  var SIZE_NAMES = { "Small": "petite", "Medium": "moyenne", "Heavy": "lourde", "Super-Heavy": "super-lourde" };
  /* The slots of a design, as its `modules` are keyed, and the kind of module each takes. */
  var SLOTS = [
    { key: "weapon", slot: "weapon", label: "Armement principal" },
    { key: "turret", slot: "turret", label: "Tourelle" },
    { key: "suspension", slot: "suspension", label: "Suspension" },
    { key: "armor", slot: "armor", label: "Blindage" },
    { key: "engine", slot: "engine", label: "Moteur" },
    { key: "special_1", slot: "special", label: "Module spécial 1" },
    { key: "special_2", slot: "special", label: "Module spécial 2" },
    { key: "special_3", slot: "special", label: "Module spécial 3" },
    { key: "special_4", slot: "special", label: "Module spécial 4" }
  ];
  /* The slots a new design, or one switched to another chassis, is filled in. */
  var CORE = ["turret", "suspension", "armor", "engine"];

  var holder = document.querySelector("#tank-designer");
  var data = { chassis: [], modules: [], upgrades: [] };
  try { data = JSON.parse(holder.dataset.designer || "{}"); } catch (error) { /* an empty designer */ }
  var chassisById = {}, moduleById = {};
  (data.chassis || []).forEach(function (c) { chassisById[c.id] = c; });
  (data.modules || []).forEach(function (m) { moduleById[m.id] = m; });

  function attached() { return ctx.state.designs; }

  function slotOf(key) { return SLOTS.filter(function (s) { return s.key === key; })[0] || null; }

  /* --- finding a design ---------------------------------------------------- */

  /* Every design, with the focus it is made on, in plan order. */
  function all() {
    var out = [];
    ctx.state.plan.forEach(function (focusId) {
      (attached()[focusId] || []).forEach(function (design) { out.push({ design: design, focusId: focusId }); });
    });
    return out;
  }

  function find(designId) {
    return all().filter(function (e) { return e.design.design === designId; })[0] || null;
  }

  function chassisOf(design) {
    return chassisById[design.chassis] ||
      { id: design.chassis, name: design.chassis.replace(/_/g, " "), icon: "", kind: "", cost: 0, requires: [] };
  }

  function moduleOf(id) {
    return moduleById[id] ||
      { id: id, name: id.replace(/_/g, " "), icon: "", slot: "", chassis: [], size: "", cost: 0, cost_percent: 0, requires: [] };
  }

  function nameOf(design) { return (design.name || "").trim() || chassisOf(design).name; }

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

  function sizeRank(size) { return Math.max(0, SIZES.indexOf(size || "Small")); }

  /* Why a module does not fit a design's chassis or turret; empty when it does. */
  function fitWhy(module, design) {
    var kind = chassisOf(design).kind;
    if (module.chassis && module.chassis.length && kind && module.chassis.indexOf(kind) === -1) {
      return "Ne va pas sur un châssis " + (KINDS[kind] || kind);
    }
    if (module.slot === "weapon") {
      var turret = design.modules.turret ? moduleOf(design.modules.turret) : null;
      if (!turret) return "Il faut d'abord une tourelle";
      if (sizeRank(module.size) > sizeRank(turret.size)) {
        return "Trop gros pour la tourelle (arme " + (SIZE_NAMES[module.size] || module.size) +
          ", tourelle " + (SIZE_NAMES[turret.size || "Small"] || turret.size) + ")";
      }
    }
    return "";
  }

  /* Why a module cannot go in a slot of a design at its date; empty when it can. */
  function moduleWhy(module, key, design, researched) {
    var slot = slotOf(key);
    if (!moduleById[module.id]) return "Module absent de ce catalogue";
    if (slot && module.slot !== slot.slot) return "Pas pour cet emplacement";
    var unique = module.family === "unique" && Object.keys(design.modules).some(function (other) {
      return other !== key && design.modules[other] === module.id;
    });
    if (unique) return "Une seule fois par conception";
    return fitWhy(module, design) || researchWhy(module.requires, researched);
  }

  /* The highest upgrade level researched for `slot` (engine, armor). */
  function maxLevel(slot, researched) {
    var upgrade = (data.upgrades || []).filter(function (u) { return u.slot === slot; })[0];
    if (!upgrade) return 0;
    return upgrade.tiers.reduce(function (top, tier) {
      return met(tier.requires, researched) ? Math.max(top, tier.up_to) : top;
    }, 0);
  }

  function levelCost(slot) {
    var upgrade = (data.upgrades || []).filter(function (u) { return u.slot === slot; })[0];
    return upgrade ? upgrade.cost_per_level : 0;
  }

  /* Why a design warns at its date: [text]. */
  function reasons(design, focusId) {
    var researched = ctx.technologies.researchedThrough(focusId);
    var out = [];
    var chassis = chassisOf(design);
    if (!chassisById[design.chassis]) out.push("Châssis absent de ce catalogue");
    else {
      var why = researchWhy(chassis.requires, researched);
      if (why) out.push("Châssis pas encore recherché : " + why.replace(/^Nécessite /, ""));
    }
    SLOTS.forEach(function (slot) {
      var id = design.modules[slot.key];
      if (!id) return;
      var why = moduleWhy(moduleOf(id), slot.key, design, researched);
      if (why) out.push(moduleOf(id).name + " : " + why);
    });
    [["engine", "engine_level", "Moteur"], ["armor", "armor_level", "Blindage"]].forEach(function (u) {
      var top = maxLevel(u[0], researched);
      if (design[u[1]] > top) out.push(u[2] + " +" + design[u[1]] + " : au plus +" + top + " à cette date");
    });
    return out;
  }

  function costOf(design) {
    var modules = Object.keys(design.modules).map(function (key) { return moduleById[design.modules[key]]; })
      .filter(Boolean);
    var flat = (chassisById[design.chassis] ? chassisById[design.chassis].cost : 0) +
      modules.reduce(function (sum, m) { return sum + m.cost; }, 0) +
      levelCost("engine") * design.engine_level + levelCost("armor") * design.armor_level;
    var percent = modules.reduce(function (sum, m) { return sum + m.cost_percent; }, 0);
    return flat * (1 + percent / 100);
  }

  function costText(design) { return costOf(design).toFixed(2); }

  /* --- editing ------------------------------------------------------------- */

  function nextId() {
    var top = 0;
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (design) {
        var n = /^t(\d+)$/.exec(design.design);
        if (n) top = Math.max(top, parseInt(n[1], 10));
      });
    });
    return "t" + (top + 1);
  }

  /* The module a core slot gets: the page's default type when it fits, else the first
     that fits and is researched, else the first that fits. */
  function defaultFor(key, design, researched) {
    var slot = slotOf(key);
    var fitting = (data.modules || []).filter(function (m) {
      return m.slot === slot.slot && !fitWhy(m, design);
    });
    var ready = fitting.filter(function (m) { return met(m.requires, researched); });
    return (ready.filter(function (m) { return m.default; })[0] || ready[0] || fitting[0] || {}).id || null;
  }

  /* Drops the modules a chassis no longer takes, and fills the empty core slots. */
  function refit(design, researched) {
    SLOTS.forEach(function (slot) {
      var id = design.modules[slot.key];
      if (id && moduleById[id] && fitWhy(moduleById[id], design)) delete design.modules[slot.key];
    });
    CORE.forEach(function (key) {
      if (design.modules[key]) return;
      var id = defaultFor(key, design, researched);
      if (id) design.modules[key] = id;
    });
    // A turret changed may leave the weapon too big for it.
    if (design.modules.weapon && fitWhy(moduleOf(design.modules.weapon), design)) delete design.modules.weapon;
  }

  /* Makes a design on `focusId` on the first chassis researched by then; returns its id. */
  function add(focusId) {
    var researched = ctx.technologies.researchedThrough(focusId);
    var chassis = (data.chassis || []).filter(function (c) { return met(c.requires, researched); })[0] ||
      (data.chassis || [])[0];
    if (!chassis) return null;
    var design = { design: nextId(), name: "", chassis: chassis.id, modules: {}, engine_level: 0, armor_level: 0 };
    refit(design, researched);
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
    if (patch.chassis) refit(design, ctx.technologies.researchedThrough(found.focusId));
    ctx.edited();
  }

  /* Puts a module in a slot, or empties it when `moduleId` is null. */
  function setModule(designId, key, moduleId) {
    var found = find(designId);
    if (!found) return;
    if (moduleId) found.design.modules[key] = moduleId; else delete found.design.modules[key];
    if (key === "turret" && found.design.modules.weapon &&
        fitWhy(moduleOf(found.design.modules.weapon), found.design)) {
      delete found.design.modules.weapon;
      ctx.say("Armement retiré : trop gros pour cette tourelle.", true);
    }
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
      return { id: equipmentId, name: "Conception supprimée", icon: "", technology: null, domain: "Blindés",
               cost: "", naval: false, design: designId };
    }
    return {
      id: equipmentId,
      name: nameOf(found.design),
      icon: chassisOf(found.design).icon,
      technology: null,
      domain: "Blindés",
      cost: costText(found.design),
      naval: false,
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

  var model = {
    PREFIX: PREFIX,
    SLOTS: SLOTS,
    KINDS: KINDS,
    SIZE_NAMES: SIZE_NAMES,
    MAX_LEVEL: MAX_LEVEL,
    data: data,
    all: all,
    find: find,
    chassisOf: chassisOf,
    moduleOf: moduleOf,
    nameOf: nameOf,
    met: met,
    researchWhy: researchWhy,
    fitWhy: fitWhy,
    moduleWhy: moduleWhy,
    maxLevel: maxLevel,
    levelCost: levelCost,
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
    /* Makes a design on `focusId` and opens it. */
    create: function (focusId) {
      var id = add(focusId);
      if (id) screen.open(id);
    },
    open: function (designId) { screen.open(designId); },
    remove: remove,

    /* Redraws the design screen when it is open. */
    render: function () { screen.render(); },

    /* The designs of a stored plan, {focus id: [design]}, kept to what a design is made of. */
    load: function (byFocus) {
      var designs = {};
      Object.keys(byFocus || {}).forEach(function (focusId) {
        var list = (byFocus[focusId] || []).filter(function (d) {
          return d && typeof d.design === "string" && typeof d.chassis === "string";
        }).map(function (d) {
          var modules = {};
          Object.keys(d.modules || {}).forEach(function (key) {
            if (slotOf(key) && typeof d.modules[key] === "string") modules[key] = d.modules[key];
          });
          return {
            design: d.design,
            name: typeof d.name === "string" ? d.name : "",
            chassis: d.chassis,
            modules: modules,
            engine_level: Math.max(0, Math.min(MAX_LEVEL, parseInt(d.engine_level, 10) || 0)),
            armor_level: Math.max(0, Math.min(MAX_LEVEL, parseInt(d.armor_level, 10) || 0))
          };
        });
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
