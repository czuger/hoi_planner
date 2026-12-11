/* The doctrine screen: the doctrines at one focus's date, drawn the way the game draws them, one
 * tab per folder (Terre, Mer, Air), its grand doctrines on top and its tracks of subdoctrines
 * side by side below, the one holding each slot then lit.
 *
 * `doctrines.js` makes it once, handing it the plan's doctrine `model`. A click on a doctrine
 * picks it on the screen's focus (moving it there if another focus had it) or takes it back;
 * the edit goes through `model.toggle`, which calls `ctx.edited`, and the redraw that follows
 * comes back through `render`. The doctrines are read off the hidden `#doct-list` rows.
 */

window.Planner.doctrineScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#doct-screen");
  var bodyEl = $("#ds-body");

  var tabs = [];
  dialog.querySelectorAll(".ps-tab").forEach(function (button) { tabs.push(button.dataset.tab); });

  var focusId = null;
  var tab = tabs[0] || "";

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function lineNumber(id) { return ctx.state.plan.indexOf(id) + 1; }

  /* --- drawing ----------------------------------------------------------- */

  /* What a doctrine says of itself at this focus: its class, a short note, and why it warns. */
  function standing(doctrine, s) {
    var line = s.lineOf[doctrine.id];
    var holder = s.after[model.slotKey(doctrine)];
    var reason;
    if (line === focusId) {
      var note = s.notes[doctrine.id];
      reason = model.clashWhy(doctrine.id, note);
      return { cls: "here" + (reason ? " broken" : ""), reason: reason,
               note: note && note.replaces ? "remplace " + model.doctrineOf(note.replaces).name : "prise ici",
               tip: "Prise à ce focus (cliquer pour la retirer)" };
    }
    if (holder === doctrine.id && !line) {
      return { cls: "base", note: "au départ", reason: "", tip: "En place dès le départ" };
    }
    if (holder === doctrine.id) {
      return { cls: "done", note: "en place · ligne " + lineNumber(line), reason: "",
               tip: "Prise au focus " + lineNumber(line) + " (cliquer pour la déplacer ici)" };
    }
    if (line && lineNumber(line) < lineNumber(focusId)) {
      return { cls: "gone", note: "ligne " + lineNumber(line) + " · remplacée", reason: "",
               tip: "Prise au focus " + lineNumber(line) + ", remplacée depuis (cliquer pour la déplacer ici)" };
    }
    if (line) {
      return { cls: "later", note: "ligne " + lineNumber(line) + " · " + (ctx.dateOf(line) || ""), reason: "",
               tip: "Prise plus tard, au focus " + lineNumber(line) + " (cliquer pour l'avancer ici)" };
    }
    return { cls: "open", note: "", reason: "",
             tip: "Cliquer pour la prendre ici" +
               (holder ? ", à la place de " + model.doctrineOf(holder).name : "") };
  }

  function card(doctrine, s, query) {
    var st = standing(doctrine, s);
    var title = [doctrine.details || doctrine.name, st.reason, st.tip].filter(Boolean).join("\n");
    var faded = query && doctrine.search.indexOf(query) === -1;
    return '<div class="ds-doc pick ' + st.cls + (faded ? " faded" : "") + '" data-id="' + esc(doctrine.id) +
      '" title="' + esc(title) + '">' +
      (doctrine.icon ? '<img src="' + esc(doctrine.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      '<span class="tx"><span class="nm">' + esc(doctrine.name) + "</span>" +
      (st.note ? '<span class="pick-note">' + esc(st.note) + "</span>" : "") + "</span>" +
      (st.reason ? '<span class="warn">⚠</span>' : "") +
      "</div>";
  }

  /* A slot's heading: its name and who holds it once this line is done. */
  function heading(name, holder) {
    return "<h3>" + esc(name) + '<span class="sub">' +
      (holder ? esc(model.doctrineOf(holder).name) : "vacant") + "</span></h3>";
  }

  function folder(s, query) {
    var grand = [], tracks = [], byTrack = {};
    model.order.forEach(function (id) {
      var doctrine = model.catalog[id];
      if (doctrine.folder !== tab) return;
      if (doctrine.grand) { grand.push(doctrine); return; }
      if (!byTrack[doctrine.slot]) { byTrack[doctrine.slot] = []; tracks.push(doctrine.slot); }
      byTrack[doctrine.slot].push(doctrine);
    });
    if (!grand.length && !tracks.length) return '<div class="ps-empty">Aucune doctrine ici.</div>';
    function draw(list) { return list.map(function (d) { return card(d, s, query); }).join(""); }
    var grandHolder = grand.length ? s.after[model.slotKey(grand[0])] : null;
    return (grand.length
        ? '<section class="ds-grand">' + heading("Grande doctrine", grandHolder) +
          '<div class="ds-row">' + draw(grand) + "</div></section>"
        : "") +
      '<div class="ds-tracks" style="grid-template-columns:repeat(' + tracks.length + ',minmax(200px,1fr))">' +
      tracks.map(function (track) {
        var holder = s.after[model.slotKey(byTrack[track][0])];
        return '<section class="ds-track">' + heading(track, holder) +
          '<div class="ds-col">' + draw(byTrack[track]) + "</div></section>";
      }).join("") + "</div>";
  }

  function renderScreen(keepScroll) {
    var plan = ctx.state.plan;
    var index = plan.indexOf(focusId);
    var s = model.at(focusId);
    var query = $("#ds-q").value.trim().toLowerCase();

    var icon = $("#ds-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#ds-focus").textContent = (index + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#ds-date").textContent = ctx.dateOf(focusId) || "";
    $("#ds-prev").disabled = index <= 0;
    $("#ds-next").disabled = index >= plan.length - 1;

    var here = {}, hits = {};
    model.order.forEach(function (id) {
      var doctrine = model.catalog[id];
      if (s.lineOf[id] === focusId) here[doctrine.folder] = (here[doctrine.folder] || 0) + 1;
      if (query && doctrine.search.indexOf(query) !== -1) hits[doctrine.folder] = true;
    });
    var pickedHere = Object.keys(here).reduce(function (n, key) { return n + here[key]; }, 0);
    var held = Object.keys(s.after).length;
    $("#ds-total").textContent = (pickedHere ? plural(pickedHere, "prise ici", "prises ici") + " · " : "") +
      plural(held, "doctrine en place", "doctrines en place") + " à cette date";

    dialog.querySelectorAll(".ps-tab").forEach(function (button) {
      var key = button.dataset.tab;
      button.classList.toggle("on", key === tab);
      button.classList.toggle("changed", !!here[key]);
      button.classList.toggle("hit", !!hits[key]);
      button.querySelector(".count").textContent = here[key] || "";
    });

    var top = bodyEl.scrollTop;
    bodyEl.innerHTML = folder(s, query);
    bodyEl.scrollTop = keepScroll ? top : 0;
  }

  function status(text) { $("#ds-status").textContent = text; }

  /* --- editing ----------------------------------------------------------- */

  bodyEl.addEventListener("click", function (e) {
    var el = e.target.closest(".ds-doc");
    if (!el) return;
    var id = el.dataset.id;
    var name = model.catalog[id].name;
    if (el.classList.contains("base")) {
      status(name + " est en place dès le départ.");
      return;
    }
    var from = model.toggle(focusId, id);
    if (from === focusId) status(name + " retirée.");
    else if (from) status(name + " déplacée depuis le focus " + lineNumber(from) +
                          " (" + (ctx.focusName(from) || from) + ").");
    else status(name + " prise.");
  });

  dialog.querySelectorAll(".ps-tab").forEach(function (button) {
    button.addEventListener("click", function () {
      tab = button.dataset.tab;
      status("");
      renderScreen(false);
    });
  });

  function go(by) {
    var plan = ctx.state.plan;
    var next = plan[plan.indexOf(focusId) + by];
    if (next === undefined) return;
    focusId = next;
    status("");
    ctx.select(next);
  }

  $("#ds-prev").addEventListener("click", function () { go(-1); });
  $("#ds-next").addEventListener("click", function () { go(1); });
  $("#ds-close").addEventListener("click", function () { dialog.close(); });
  $("#ds-q").addEventListener("input", function () { renderScreen(true); });
  dialog.addEventListener("close", function () { focusId = null; });

  return {
    /* Opens the screen at a focus's date, on the folder of the first doctrine it picks. */
    open: function (id) {
      focusId = id;
      status("");
      var first = (ctx.state.doctrines[id] || []).filter(function (doctrineId) {
        return model.catalog[doctrineId];
      })[0];
      if (first) tab = model.catalog[first].folder;
      if (!dialog.open) dialog.showModal();
      renderScreen(false);
    },

    /* Draws the screen again after an edit, or closes it if its focus has left the plan. */
    render: function () {
      if (!dialog.open || focusId === null) return;
      if (ctx.state.plan.indexOf(focusId) === -1) { dialog.close(); return; }
      renderScreen(true);
    }
  };
};
