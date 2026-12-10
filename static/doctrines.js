/* The doctrines: their tab of the catalog, and their column of the plan.
 *
 * `app.js` owns the plan and calls `Planner.doctrinePane(ctx)` once. What is edited here is
 * `ctx.state.doctrines`, {focus id: [doctrine ids]}: a doctrine is picked from the date of the
 * focus it is written on. It costs experience, not time, so nothing is dated by it.
 *
 * A folder (Terre, Mer, Air) holds one grand doctrine at a time and each of its tracks one
 * subdoctrine: that is a doctrine's slot. Picking another for a slot already held is a switch,
 * which the game allows, so the chip only says what it replaces (Germany's starting doctrines
 * hold their slots from the start); two for one slot on the same line is what warns. These
 * rules live only here.
 */

window.Planner.doctrinePane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var taken = Planner.taken;
  var $ = function (sel) { return document.querySelector(sel); };
  var listEl = $("#doct-list");
  var linesEl = $("#lines");
  var catalog = {};   // doctrine id -> {name, icon, folder, slot, grand, starting, details}
  var starting = [];  // the doctrines Germany starts with, in page order

  listEl.querySelectorAll(".row").forEach(function (row) {
    var image = row.querySelector("img");
    var doctrine = {
      name: row.querySelector(".nm").textContent,
      icon: image ? image.getAttribute("src") : "",
      folder: row.dataset.folder,
      slot: row.dataset.slot,
      grand: row.hasAttribute("data-grand"),
      starting: row.hasAttribute("data-starting"),
      details: row.title
    };
    catalog[row.dataset.id] = doctrine;
    if (doctrine.starting) starting.push(row.dataset.id);
  });

  function attached() { return ctx.state.doctrines; }

  /* A doctrine a lost catalog entry still names. */
  function doctrineOf(id) {
    return catalog[id] ||
      { name: id.replace(/_/g, " "), icon: "", folder: "", slot: id, grand: false, details: "" };
  }

  /* Where a doctrine sits: one per folder and track, the grand doctrines being a track of
     their own. */
  function slotKey(doctrine) { return doctrine.folder + "|" + doctrine.slot; }

  function slotName(doctrine) {
    return doctrine.grand ? doctrine.folder + " · grande doctrine" : doctrine.folder + " › " + doctrine.slot;
  }

  /* Who holds each slot from the start: Germany's starting doctrines. */
  function startingHolders() {
    var holders = Object.create(null);
    starting.forEach(function (id) { holders[slotKey(catalog[id])] = id; });
    return holders;
  }

  /* Walks the plan line by line, chip by chip, and says for each planned doctrine what it
     replaces and whether its line picks two for one slot; `holders` comes back as the slots
     stand once `untilFocus` is done (the whole plan when it is null). */
  function walk(untilFocus) {
    var holders = startingHolders();
    var notes = {};  // doctrine id -> {replaces, clash}
    var plan = ctx.state.plan;
    for (var i = 0; i < plan.length; i++) {
      var onLine = Object.create(null);
      (attached()[plan[i]] || []).forEach(function (id) {
        var key = slotKey(doctrineOf(id));
        var held = holders[key];
        notes[id] = {
          replaces: held && held !== id ? held : null,
          clash: onLine[key] || null
        };
        onLine[key] = id;
        holders[key] = id;
      });
      if (plan[i] === untilFocus) break;
    }
    return { holders: holders, notes: notes };
  }

  function allPicked() {
    return Object.keys(attached()).reduce(function (all, focusId) {
      return all.concat(attached()[focusId]);
    }, []);
  }

  /* --- drawing ----------------------------------------------------------- */

  function renderList() {
    var q = $("#doct-q").value.trim().toLowerCase();
    var folder = $("#doct-folder").value;
    var kind = $("#doct-kind").value;
    var hide = $("#doct-hide").checked;
    var onlyReady = $("#doct-ready").checked;
    var picked = taken(allPicked());
    var selected = ctx.selectedFocus();
    var holders = walk(selected).holders;
    var shown = 0;

    listEl.querySelectorAll(".row").forEach(function (row) {
      var id = row.dataset.id;
      var doctrine = catalog[id];
      var isPicked = !!picked[id];
      var holds = holders[slotKey(doctrine)] === id;
      var match = (!q || row.dataset.name.indexOf(q) !== -1) &&
                  (!folder || doctrine.folder === folder) &&
                  (!kind || (kind === "grand") === doctrine.grand) &&
                  !(hide && isPicked) &&
                  !(onlyReady && holds && !isPicked);
      row.classList.toggle("hidden", !match);
      row.classList.toggle("picked", isPicked);
      row.classList.toggle("locked", holds && !isPicked);
      row.querySelector(".add").textContent = isPicked ? "✓" : (holds ? "🔒" : "+");
      if (match) shown++;
    });

    hideEmptyHeadings();
    $("#doct-count").textContent = shown + "/" + Object.keys(catalog).length;
  }

  /* A track heading with no row left under it is noise, and so is a folder heading with no
     track left. */
  function hideEmptyHeadings() {
    var folderHead = null, slotHead = null, folderUsed = false, slotUsed = false;
    function closeSlot() { if (slotHead) slotHead.classList.toggle("hidden", !slotUsed); slotUsed = false; }
    function closeFolder() { if (folderHead) folderHead.classList.toggle("hidden", !folderUsed); folderUsed = false; }
    Array.prototype.forEach.call(listEl.children, function (el) {
      if (el.classList.contains("domain")) {
        closeSlot();
        closeFolder();
        folderHead = el;
        slotHead = null;
      } else if (el.classList.contains("section")) {
        closeSlot();
        slotHead = el;
      } else if (!el.classList.contains("hidden")) {
        slotUsed = folderUsed = true;
      }
    });
    closeSlot();
    closeFolder();
  }

  function chip(id, note) {
    var doctrine = doctrineOf(id);
    var reason = note && note.clash
      ? "Deux doctrines pour l'emplacement « " + slotName(doctrine) + " » sur cette ligne : " +
        doctrineOf(note.clash).name + " et " + doctrine.name
      : "";
    var facts = note && note.replaces ? "remplace " + doctrineOf(note.replaces).name : slotName(doctrine);
    return '<div class="chip' + (reason ? " broken" : "") +
      '" draggable="true" data-id="' + esc(id) + '">' +
      (doctrine.icon ? '<img src="' + esc(doctrine.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      '<span class="nm" title="' + esc(doctrine.details || doctrine.name) + '">' + esc(doctrine.name) + "</span>" +
      (reason ? '<span class="warn" title="' + esc(reason) + '">⚠</span>' : "") +
      '<span class="facts" title="' + esc(slotName(doctrine)) + '">' + esc(facts) + "</span>" +
      '<button data-act="rm" title="Retirer">✕</button></div>';
  }

  /* Fills the doctrine cell of every line; says how many there are. */
  function renderCells() {
    var notes = walk(null).notes;
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (line) {
      var ids = attached()[line.dataset.focus] || [];
      line.querySelector(".doct").innerHTML = ids.map(function (id) {
        count++;
        if (notes[id] && notes[id].clash) broken++;
        return chip(id, notes[id]);
      }).join("");
    });
    return { count: count, broken: broken };
  }

  /* --- the catalog and the column ------------------------------------------ */

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row) return;
    var id = row.dataset.id;
    var selected = ctx.selectedFocus();
    if (taken(allPicked())[id]) {
      Planner.detach(attached(), id);
    } else if (selected === null) {
      ctx.say("Planifiez d'abord un focus : une doctrine se prend à sa date.", false);
      return;
    } else {
      attached()[selected] = (attached()[selected] || []).concat([id]);
    }
    ctx.edited();
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".doct .chip button");
    if (!button || button.dataset.act !== "rm") return;
    Planner.detach(attached(), button.closest(".chip").dataset.id);
    ctx.edited();
  });
  Planner.dragChips(linesEl, ".doct", attached, ctx.edited);

  ["#doct-q", "#doct-folder", "#doct-kind", "#doct-hide", "#doct-ready"].forEach(function (sel) {
    $(sel).addEventListener(sel === "#doct-q" ? "input" : "change", renderList);
  });

  return {
    /* Redraws the tab and the column; returns what the plan's total says. */
    render: function () {
      renderList();
      return renderCells();
    }
  };
};
