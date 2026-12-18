/* Snapshots down the plan: what production lines and construction projects are made of.
 *
 * A plan keeps, on each focus that changes one, a snapshot of it as it stands from that date,
 * {focus id: [snapshot]}, each snapshot naming what it is a snapshot of under `key` (`line`,
 * `project`): the first one down the plan starts it, each later one replaces it, and one with
 * no factory stops it. So what runs at a focus is a walk down the plan to it (`running`), made
 * here and in `src/domain/snapshot.rs`, the server's copy for the exported file and its text:
 * change the rule in one and change it in the other.
 *
 * `production.js` and `construction.js` each make one, handing it where their snapshots are
 * kept (`attached`), the plan's order (`plan`), the key, the fields a snapshot holds besides
 * it, and the prefix of a new id. With `byId`, what runs is listed in the order of its ids'
 * numbers rather than the order it started, and `move` reorders it by renumbering them.
 * Nothing here redraws: the caller does, after an edit.
 */

window.Planner.snapshots = function (options) {
  "use strict";

  var KEY = options.key;
  var FIELDS = options.fields;
  var attached = options.attached;
  var plan = options.plan;

  function value(snapshot, field) {
    return snapshot[field] === undefined ? null : snapshot[field];
  }

  function copy(snapshot) {
    var out = {};
    out[KEY] = snapshot[KEY];
    FIELDS.forEach(function (f) { out[f] = value(snapshot, f); });
    return out;
  }

  function same(a, b) {
    return !!a && !!b && FIELDS.every(function (f) { return value(a, f) === value(b, f); });
  }

  function copyAll(state) {
    var out = {};
    Object.keys(state).forEach(function (k) { out[k] = copy(state[k]); });
    return out;
  }

  /* What runs once `focusId` is done, or at the end of the plan when it is null:
     `items`, what is running, in the order it started, each {now, before, born,
     here}; `stopped`, what this focus stops, each {now, before}. `before` is it
     just before this focus (null when it starts here), `born` the focus that
     started it, `here` whether this focus changes it. */
  function running(focusId) {
    var state = {}, born = {}, first = [];
    var order = plan();
    var last = focusId === null ? order.length - 1 : order.indexOf(focusId);
    var result = { items: [], stopped: [] };
    for (var i = 0; i <= last; i++) {
      var id = order[i];
      var here = i === last && focusId !== null;
      var before = here ? copyAll(state) : null;
      (attached()[id] || []).forEach(function (snapshot) {
        var key = snapshot[KEY];
        var was = state[key] || null;
        if (same(was, snapshot) || (!was && !snapshot.factories)) return;
        if (!snapshot.factories) {
          delete state[key];
          if (here) result.stopped.push({ now: copy(snapshot), before: was });
          return;
        }
        if (!was) {
          born[key] = id;
          if (first.indexOf(key) === -1) first.push(key);
        }
        state[key] = copy(snapshot);
      });
      if (here) result.before = before;
    }
    if (options.byId) first.sort(byId);
    first.forEach(function (key) {
      if (!state[key]) return;
      var before = result.before ? result.before[key] || null : null;
      result.items.push({
        now: state[key],
        before: before,
        born: born[key],
        here: focusId !== null && !same(before, state[key])
      });
    });
    return result;
  }

  /* It as it stands just before `focusId`, or null if it is not running then. */
  function before(focusId, key) {
    var order = plan(), was = null;
    for (var i = 0; i < order.indexOf(focusId); i++) {
      (attached()[order[i]] || []).forEach(function (snapshot) {
        if (snapshot[KEY] === key) was = snapshot.factories ? copy(snapshot) : null;
      });
    }
    return was;
  }

  /* Drops the snapshots that change nothing, which an edit further up can leave. */
  function prune() {
    var state = {};
    plan().forEach(function (focusId) {
      var kept = (attached()[focusId] || []).filter(function (snapshot) {
        var key = snapshot[KEY];
        var was = state[key] || null;
        if (same(was, snapshot) || (!was && !snapshot.factories)) return false;
        if (snapshot.factories) state[key] = copy(snapshot); else delete state[key];
        return true;
      });
      if (kept.length) attached()[focusId] = kept; else delete attached()[focusId];
    });
  }

  function entryAt(focusId, key) {
    return (attached()[focusId] || []).filter(function (snapshot) { return snapshot[KEY] === key; })[0] || null;
  }

  /* Hands what an edit changes down to the later snapshots that still held the
     old value, so a later change of factories does not undo a switch made here. */
  function carry(focusId, key, from, to) {
    var order = plan();
    FIELDS.forEach(function (f) {
      if (value(from, f) === value(to, f)) return;
      // A stop is not a number of factories to hand down.
      if (f === "factories" && (!from.factories || !to.factories)) return;
      for (var i = order.indexOf(focusId) + 1; i < order.length; i++) {
        var later = entryAt(order[i], key);
        if (!later) continue;
        if (value(later, f) !== value(from, f)) break;
        later[f] = to[f];
      }
    });
  }

  /* Changes it from `focusId` on; an edit leaving it as it was before drops this
     focus's snapshot. Says whether there was anything to change. */
  function set(focusId, key, patch) {
    var was = before(focusId, key);
    var current = entryAt(focusId, key) || was;
    if (!current) return false;
    var next = copy(current);
    Object.keys(patch).forEach(function (f) { next[f] = patch[f]; });
    // Replaced where it stood, so editing it does not move it down the list.
    var list = (attached()[focusId] || []).slice();
    var at = list.findIndex(function (snapshot) { return snapshot[KEY] === key; });
    if (at === -1) at = list.length; else list.splice(at, 1);
    if (!same(next, was)) list.splice(at, 0, next);
    attached()[focusId] = list;
    carry(focusId, key, current, next);
    prune();
    return true;
  }

  function nextId() {
    var top = 0;
    var pattern = new RegExp("^" + options.prefix + "(\\d+)$");
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (snapshot) {
        var n = pattern.exec(snapshot[KEY]);
        if (n) top = Math.max(top, parseInt(n[1], 10));
      });
    });
    return options.prefix + (top + 1);
  }

  function idNumber(key) {
    var n = new RegExp("^" + options.prefix + "(\\d+)$").exec(key);
    return n ? parseInt(n[1], 10) : Infinity;
  }

  /* The order ids are listed in when `byId`: their number, so the order they were made in. */
  function byId(a, b) {
    return idNumber(a) - idNumber(b) || (a < b ? -1 : a > b ? 1 : 0);
  }

  /* Moves `key` just before `target`, or just after it when `after`, in the order
     of ids: every id is renumbered to its new place, as the number is the order.
     Returns {old id: new id}, or null when nothing moved. */
  function move(key, target, after) {
    var keys = [];
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (snapshot) {
        if (keys.indexOf(snapshot[KEY]) === -1) keys.push(snapshot[KEY]);
      });
    });
    keys.sort(byId);
    if (key === target || keys.indexOf(key) === -1 || keys.indexOf(target) === -1) return null;
    keys.splice(keys.indexOf(key), 1);
    keys.splice(keys.indexOf(target) + (after ? 1 : 0), 0, key);
    var renamed = {};
    keys.forEach(function (k, i) { renamed[k] = options.prefix + (i + 1); });
    Object.keys(attached()).forEach(function (focusId) {
      attached()[focusId].forEach(function (snapshot) { snapshot[KEY] = renamed[snapshot[KEY]]; });
    });
    return renamed;
  }

  /* Starts one on `focusId` from its fields; returns its id. */
  function add(focusId, fields) {
    var snapshot = copy(fields);
    snapshot[KEY] = nextId();
    attached()[focusId] = (attached()[focusId] || []).concat([snapshot]);
    return snapshot[KEY];
  }

  /* Takes this focus's change back. */
  function undo(focusId, key) {
    attached()[focusId] = (attached()[focusId] || []).filter(function (snapshot) { return snapshot[KEY] !== key; });
    if (!attached()[focusId].length) delete attached()[focusId];
    prune();
  }

  /* Takes it out of the plan, every snapshot of it; returns how many focuses
     further down had changed it. */
  function remove(key) {
    var all = 0;
    Object.keys(attached()).forEach(function (focusId) {
      var kept = attached()[focusId].filter(function (snapshot) { return snapshot[KEY] !== key; });
      all += attached()[focusId].length - kept.length;
      if (kept.length) attached()[focusId] = kept; else delete attached()[focusId];
    });
    return Math.max(0, all - 1);
  }

  return {
    copy: copy,
    same: same,
    running: running,
    set: set,
    add: add,
    undo: undo,
    remove: remove,
    move: move
  };
};
