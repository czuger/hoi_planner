/* The two designers a design is made in: what is particular to tanks and to aircraft.
 *
 * `designs.js` calls `Planner.designKinds(helpers)` once, `helpers` giving it `met` and
 * `researchWhy`. Each kind reads its designer from the JSON of a hidden element (`#tank-designer`,
 * `#aircraft-designer`) and answers the same questions: its frames (a tank's chassis, an
 * aircraft's airframe) and modules, the slots a design has and how the screen lays them out,
 * why a module does not fit a slot, how a design is refitted when its frame changes, its
 * upgrades, what else makes it warn, and its cost.
 *
 * The costs are the same sums as `TankDesigner::cost` and `AircraftDesigner::cost` in
 * `src/domain/`, which the exported file and its text are written from. Change one and change
 * the other.
 */

window.Planner.designKinds = function (helpers) {
  "use strict";

  var met = helpers.met;

  function read(selector, empty) {
    var holder = document.querySelector(selector);
    try { return JSON.parse((holder && holder.dataset.designer) || "{}"); } catch (error) { return empty; }
  }

  function byId(list) {
    var out = {};
    (list || []).forEach(function (entry) { out[entry.id] = entry; });
    return out;
  }

  function unknownModule(id) {
    return { id: id, name: id.replace(/_/g, " "), icon: "", slot: "", cost: 0, cost_percent: 0, requires: [] };
  }

  /* The sum both designers share: the frame and the modules, changed by the modules' percents. */
  function sum(frameCost, modules, extra) {
    var flat = frameCost + extra + modules.reduce(function (total, m) { return total + m.cost; }, 0);
    var percent = modules.reduce(function (total, m) { return total + m.cost_percent; }, 0);
    return flat * (1 + percent / 100);
  }

  function modulesOf(design, moduleById) {
    return Object.keys(design.modules).map(function (key) { return moduleById[design.modules[key]]; })
      .filter(Boolean);
  }

  /* --- tanks ------------------------------------------------------------- */

  function tank() {
    var data = read("#tank-designer", {});
    var frames = data.chassis || [];
    var modules = data.modules || [];
    var upgradesData = data.upgrades || [];
    var frameById = byId(frames), moduleById = byId(modules);
    var SIZES = ["Small", "Medium", "Heavy", "Super-Heavy"];
    var KINDS = {
      "Light": "léger", "Medium": "moyen", "Heavy": "lourd", "Super-Heavy": "super-lourd",
      "Modern": "moderne", "Amphibious": "amphibie"
    };
    var SIZE_NAMES = { "Small": "petite", "Medium": "moyenne", "Heavy": "lourde", "Super-Heavy": "super-lourde" };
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

    function frameOf(design) {
      return frameById[design.chassis] ||
        { id: design.chassis, name: design.chassis.replace(/_/g, " "), icon: "", kind: "", cost: 0, requires: [] };
    }

    function moduleOf(id) { return moduleById[id] || unknownModule(id); }

    function sizeRank(size) { return Math.max(0, SIZES.indexOf(size || "Small")); }

    function fitWhy(module, key, design) {
      var kind = frameOf(design).kind;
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

    function repeatWhy(module, key, design) {
      var twice = module.family === "unique" && Object.keys(design.modules).some(function (other) {
        return other !== key && design.modules[other] === module.id;
      });
      return twice ? "Une seule fois par conception" : "";
    }

    function upgradeOf(slot) { return upgradesData.filter(function (u) { return u.slot === slot; })[0]; }

    function maxLevel(slot, researched) {
      var upgrade = upgradeOf(slot);
      if (!upgrade) return 0;
      return upgrade.tiers.reduce(function (top, tier) {
        return met(tier.requires, researched) ? Math.max(top, tier.up_to) : top;
      }, 0);
    }

    function levelCost(slot) {
      var upgrade = upgradeOf(slot);
      return upgrade ? upgrade.cost_per_level : 0;
    }

    var UPGRADES = [
      { slot: "engine", field: "engine_level", label: "Amélioration du moteur", short: "Moteur" },
      { slot: "armor", field: "armor_level", label: "Amélioration du blindage", short: "Blindage" }
    ];

    /* The module a core slot gets: the page's default type when it fits, else the first
       that fits and is researched, else the first that fits. */
    function defaultFor(key, design, researched) {
      var slot = SLOTS.filter(function (s) { return s.key === key; })[0];
      var fitting = modules.filter(function (m) { return m.slot === slot.slot && !fitWhy(m, key, design); });
      var ready = fitting.filter(function (m) { return met(m.requires, researched); });
      return (ready.filter(function (m) { return m.default; })[0] || ready[0] || fitting[0] || {}).id || null;
    }

    return {
      name: "tank",
      letter: "t",
      domain: "Blindés",
      noun: "char",
      frameNoun: "Châssis",
      empty: !frames.length,
      frames: frames,
      modules: modules,
      frameById: frameById,
      moduleById: moduleById,
      frameOf: frameOf,
      moduleOf: moduleOf,
      keys: SLOTS.map(function (s) { return s.key; }),
      slots: function () { return SLOTS; },
      /* The board's three columns: the chassis's picture heads the first. */
      layout: function () {
        return [["weapon", "turret"], ["suspension", "armor", "engine"],
          ["special_1", "special_2", "special_3", "special_4"]];
      },
      frameGroups: function () {
        var groups = [], at = {};
        frames.forEach(function (c) {
          if (!(c.kind in at)) { at[c.kind] = groups.length; groups.push({ label: "Char " + (KINDS[c.kind] || c.kind), frames: [] }); }
          groups[at[c.kind]].frames.push(c);
        });
        return groups;
      },
      frameNote: function (frame) { return "Char " + (KINDS[frame.kind] || frame.kind) + " · châssis " + frame.cost; },
      moduleFacts: function (m) { return m.size ? "taille " + (SIZE_NAMES[m.size] || m.size) : ""; },
      designFacts: function () { return null; },
      fitWhy: fitWhy,
      repeatWhy: repeatWhy,
      upgrades: UPGRADES,
      maxLevel: maxLevel,
      levelCost: levelCost,
      /* Drops the modules a chassis no longer takes, and fills the empty core slots. */
      refit: function (design, researched) {
        SLOTS.forEach(function (slot) {
          var id = design.modules[slot.key];
          if (id && moduleById[id] && fitWhy(moduleById[id], slot.key, design)) delete design.modules[slot.key];
        });
        CORE.forEach(function (key) {
          if (design.modules[key]) return;
          var id = defaultFor(key, design, researched);
          if (id) design.modules[key] = id;
        });
        if (design.modules.weapon && fitWhy(moduleOf(design.modules.weapon), "weapon", design)) delete design.modules.weapon;
      },
      /* A turret changed may leave the weapon too big for it: what is said when it is dropped. */
      afterModule: function (design, key) {
        if (key !== "turret" || !design.modules.weapon || !fitWhy(moduleOf(design.modules.weapon), "weapon", design)) return "";
        delete design.modules.weapon;
        return "Armement retiré : trop gros pour cette tourelle.";
      },
      extraReasons: function (design, researched) {
        var out = [];
        UPGRADES.forEach(function (u) {
          var top = maxLevel(u.slot, researched);
          if (design[u.field] > top) out.push(u.short + " +" + design[u.field] + " : au plus +" + top + " à cette date");
        });
        return out;
      },
      cost: function (design) {
        return sum(frameById[design.chassis] ? frameById[design.chassis].cost : 0, modulesOf(design, moduleById),
          levelCost("engine") * design.engine_level + levelCost("armor") * design.armor_level);
      }
    };
  }

  /* --- aircraft ---------------------------------------------------------- */

  function aircraft() {
    var data = read("#aircraft-designer", {});
    var frames = data.airframes || [];
    var modules = data.modules || [];
    var frameById = byId(frames), moduleById = byId(modules);
    var MAX_WEAPONS = 5, MAX_SPECIALS = 7;
    var SIZE_NAMES = { "Small": "Petite cellule", "Medium": "Cellule moyenne", "Large": "Grande cellule" };
    var SIZE_OF = { "Small": "petite", "Medium": "moyenne", "Large": "grande" };
    var KEYS = [];
    var i;
    for (i = 1; i <= MAX_WEAPONS; i++) KEYS.push("weapon_" + i);
    KEYS.push("engine");
    for (i = 1; i <= MAX_SPECIALS; i++) KEYS.push("special_" + i);

    function frameOf(design) {
      return frameById[design.chassis] ||
        { id: design.chassis, name: design.chassis.replace(/_/g, " "), icon: "", size: "", cost: 0, weight: 0,
          weapon_slots: MAX_WEAPONS, special_slots: MAX_SPECIALS, requires: [] };
    }

    function moduleOf(id) { return moduleById[id] || unknownModule(id); }

    function slotKind(key) { return key === "engine" ? "engine" : key.split("_")[0]; }

    /* The slots of a design: its airframe's weapons, the first being the main armament, its
       engine and its special slots. */
    function slots(design) {
      var frame = frameOf(design);
      var out = [];
      for (var w = 1; w <= frame.weapon_slots; w++) {
        out.push({ key: "weapon_" + w, slot: "weapon", label: w === 1 ? "Armement principal" : "Armement secondaire " + (w - 1) });
      }
      out.push({ key: "engine", slot: "engine", label: "Moteur" });
      for (var s = 1; s <= frame.special_slots; s++) {
        out.push({ key: "special_" + s, slot: "special", label: "Module spécial " + s });
      }
      return out;
    }

    function rulesFor(module, frame) {
      return (module.frames || []).filter(function (rule) {
        if (rule.size && rule.size !== frame.size) return false;
        if (rule.except === "carrier" && frame.carrier) return false;
        if (rule.except === "supersonic" && frame.supersonic) return false;
        return true;
      });
    }

    function fitWhy(module, key, design) {
      var frame = frameOf(design);
      if (!frame.size) return "";
      var rules = rulesFor(module, frame);
      if (!rules.length) return "Ne va pas sur cette cellule";
      if (key === "weapon_1") {
        if (!module.main) return "Ne peut pas être l'armement principal";
        if (!rules.some(function (rule) { return !rule.secondary; })) {
          return "Seulement en armement secondaire sur une " + (SIZE_OF[frame.size] || frame.size) + " cellule";
        }
      }
      return "";
    }

    function repeatWhy(module, key, design) {
      if (!module.unique) return "";
      var twice = Object.keys(design.modules).some(function (other) {
        var held = moduleById[design.modules[other]];
        return other !== key && held && held.unique === module.unique;
      });
      return twice ? "Un seul « " + module.unique + " » par conception" : "";
    }

    function weightAndThrust(design) {
      var held = modulesOf(design, moduleById);
      return {
        weight: frameOf(design).weight + held.reduce(function (total, m) { return total + (m.weight || 0); }, 0),
        thrust: held.reduce(function (total, m) { return total + (m.thrust || 0); }, 0)
      };
    }

    function round(n) { return Math.round(n * 100) / 100; }

    return {
      name: "aircraft",
      letter: "a",
      domain: "Aviation",
      noun: "avion",
      frameNoun: "Cellule",
      empty: !frames.length,
      frames: frames,
      modules: modules,
      frameById: frameById,
      moduleById: moduleById,
      frameOf: frameOf,
      moduleOf: moduleOf,
      keys: KEYS,
      slots: slots,
      /* The board's three columns: the airframe's picture and engine, the weapons, the specials. */
      layout: function (design) {
        var keys = slots(design).map(function (s) { return s.key; });
        return [["engine"],
          keys.filter(function (k) { return slotKind(k) === "weapon"; }),
          keys.filter(function (k) { return slotKind(k) === "special"; })];
      },
      frameGroups: function () {
        var groups = [], at = {};
        frames.forEach(function (f) {
          if (!(f.size in at)) { at[f.size] = groups.length; groups.push({ label: SIZE_NAMES[f.size] || f.size, frames: [] }); }
          groups[at[f.size]].frames.push(f);
        });
        return groups;
      },
      frameNote: function (frame) {
        return (SIZE_NAMES[frame.size] || frame.size || "Cellule") + (frame.carrier ? " embarquée" : "") +
          " · " + frame.weapon_slots + " armes, " + frame.special_slots + " modules spéciaux · cellule " + frame.cost;
      },
      moduleFacts: function (m) {
        return [m.thrust ? "poussée " + m.thrust : "", m.weight ? "poids " + m.weight : ""].filter(Boolean).join(" · ");
      },
      /* The weight the engines must carry, shown on the board: {text, heavy}. */
      designFacts: function (design) {
        var wt = weightAndThrust(design);
        return { text: "Poussée " + round(wt.thrust) + " · poids " + round(wt.weight), heavy: wt.weight > wt.thrust };
      },
      fitWhy: fitWhy,
      repeatWhy: repeatWhy,
      upgrades: [],
      maxLevel: function () { return 0; },
      levelCost: function () { return 0; },
      /* Drops the modules the airframe no longer takes or has no slot for, and gives it an
         engine when it has none: the first that fits and is researched, else the first that fits. */
      refit: function (design, researched) {
        var keys = slots(design).map(function (s) { return s.key; });
        Object.keys(design.modules).forEach(function (key) {
          var module = moduleById[design.modules[key]];
          if (keys.indexOf(key) === -1 || (module && fitWhy(module, key, design))) delete design.modules[key];
        });
        if (design.modules.engine) return;
        var fitting = modules.filter(function (m) { return m.slot === "engine" && !fitWhy(m, "engine", design); });
        var ready = fitting.filter(function (m) { return met(m.requires, researched); });
        var engine = ready[0] || fitting[0];
        if (engine) design.modules.engine = engine.id;
      },
      afterModule: function () { return ""; },
      extraReasons: function (design) {
        var out = [];
        if (!design.modules.weapon_1) out.push("Pas d'armement principal");
        if (!design.modules.engine) out.push("Pas de moteur");
        return out;
      },
      cost: function (design) {
        return sum(frameById[design.chassis] ? frameById[design.chassis].cost : 0, modulesOf(design, moduleById), 0);
      }
    };
  }

  return { tank: tank(), aircraft: aircraft() };
};
