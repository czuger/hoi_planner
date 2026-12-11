/* The event screen: the events and decisions at one focus's date, one tab for the events and one
 * for the decisions, each grouped by its page or category, an event planned here drawn the way
 * the game draws one, with its options as buttons.
 *
 * `events.js` makes it once, handing it the plan's event `model`. A click on an entry plans it
 * on the screen's focus (moving it there if another focus had it) or takes it back, and a click
 * on an option chooses it; the edit goes through the model, which calls `ctx.edited`, and the
 * redraw that follows comes back through `render`. The entries are read off the hidden
 * `#event-list` rows.
 */

window.Planner.eventScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#event-screen");
  var bodyEl = $("#es-body");

  var focusId = null;
  var tab = "event";

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function lineNumber(id) { return ctx.state.plan.indexOf(id) + 1; }

  /* --- drawing ----------------------------------------------------------- */

  /* What an entry says of itself at this focus: its class, a short note, and why it warns. */
  function standing(entry, s) {
    var line = s.lineOf[entry.id];
    var cost = entry.cost ? entry.cost + " PP" : "";
    var option = model.chosen(entry.id);
    var reason;
    if (line === focusId) {
      reason = model.why(entry, s.done);
      return { cls: "here" + (reason ? " broken" : ""), reason: reason,
               note: [cost, entry.kind === "decision" ? "prise ici" : "ici"].filter(Boolean).join(" · "),
               tip: "Prévu à ce focus (cliquer pour le retirer)" };
    }
    if (line && lineNumber(line) < lineNumber(focusId)) {
      return { cls: "done", reason: "", note: "ligne " + lineNumber(line) + (option ? " → " + option : ""),
               tip: "Prévu au focus " + lineNumber(line) + " (cliquer pour le déplacer ici)" };
    }
    if (line) {
      return { cls: "later", reason: "", note: "ligne " + lineNumber(line) + " · " + (ctx.dateOf(line) || ""),
               tip: "Prévu plus tard, au focus " + lineNumber(line) + " (cliquer pour l'avancer ici)" };
    }
    reason = model.why(entry, s.done);
    var from = reason ? model.availableOn(entry) : null;
    return { cls: reason ? "locked" : "open", reason: reason,
             note: [cost, from ? "dès le " + from : ""].filter(Boolean).join(" · "),
             tip: reason ? "" : "Disponible (cliquer pour le prévoir ici)" };
  }

  /* An event planned here lists its options as the game does; the one meant to be taken lit. */
  function optionButtons(entry) {
    if (entry.kind !== "event" || !entry.options.length) return "";
    var place = entry.options.indexOf(model.chosen(entry.id));
    return '<div class="es-options">' + entry.options.map(function (option, i) {
      return '<button data-act="option" data-place="' + i + '"' + (i === place ? ' class="on"' : "") +
        ' title="' + (i === place ? "Option choisie (cliquer pour l'oublier)" : "Prendre cette option") + '">' +
        esc(option) + "</button>";
    }).join("") + "</div>";
  }

  function card(entry, s, query) {
    var st = standing(entry, s);
    var lines = [entry.name].concat(entry.options.map(function (option, i) { return (i + 1) + ". " + option; }));
    var title = lines.concat([st.reason, st.tip]).filter(Boolean).join("\n");
    var faded = query && entry.search.indexOf(query) === -1;
    return '<div class="es-entry pick ' + st.cls + (faded ? " faded" : "") + '" data-id="' + esc(entry.id) +
      '" title="' + esc(title) + '">' +
      '<div class="es-top">' +
      (entry.icon ? '<img src="' + esc(entry.icon) + '" alt="" loading="lazy">' : "") +
      '<span class="tx"><span class="nm">' + esc(entry.name) + "</span>" +
      (st.note ? '<span class="pick-note">' + esc(st.note) + "</span>" : "") + "</span>" +
      (st.reason ? '<span class="warn">' + (st.cls === "locked" ? "🔒" : "⚠") + "</span>" : "") +
      "</div>" +
      (st.cls.indexOf("here") === 0 ? optionButtons(entry) : "") +
      "</div>";
  }

  function entries(s, query, onlyReady) {
    var sections = [], bySection = {};
    model.order.forEach(function (id) {
      var entry = model.catalog[id];
      if (entry.kind !== tab) return;
      if (onlyReady && !s.lineOf[id] && model.why(entry, s.done)) return;
      if (!bySection[entry.section]) { bySection[entry.section] = []; sections.push(entry.section); }
      bySection[entry.section].push(entry);
    });
    if (!sections.length) return '<div class="ps-empty">Rien à prévoir ici.</div>';
    return sections.map(function (name) {
      return '<section class="es-section"><h3>' + esc(name) + "</h3>" +
        '<div class="es-grid">' + bySection[name].map(function (entry) {
          return card(entry, s, query);
        }).join("") + "</div></section>";
    }).join("");
  }

  function renderScreen(keepScroll) {
    var plan = ctx.state.plan;
    var index = plan.indexOf(focusId);
    var s = model.at(focusId);
    var query = $("#es-q").value.trim().toLowerCase();
    var onlyReady = $("#es-ready").checked;

    var icon = $("#es-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#es-focus").textContent = (index + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#es-date").textContent = ctx.dateOf(focusId) || "";
    $("#es-prev").disabled = index <= 0;
    $("#es-next").disabled = index >= plan.length - 1;

    var here = {}, hits = {};
    model.order.forEach(function (id) {
      var entry = model.catalog[id];
      if (s.lineOf[id] === focusId) here[entry.kind] = (here[entry.kind] || 0) + 1;
      if (query && entry.search.indexOf(query) !== -1) hits[entry.kind] = true;
    });
    $("#es-total").textContent = [
      here.event ? plural(here.event, "événement prévu ici", "événements prévus ici") : "",
      here.decision ? plural(here.decision, "décision prise ici", "décisions prises ici") : ""
    ].filter(Boolean).join(" · ");

    dialog.querySelectorAll(".ps-tab").forEach(function (button) {
      var key = button.dataset.tab;
      button.classList.toggle("on", key === tab);
      button.classList.toggle("changed", !!here[key]);
      button.classList.toggle("hit", !!hits[key]);
      button.querySelector(".count").textContent = here[key] || "";
    });

    var top = bodyEl.scrollTop;
    bodyEl.innerHTML = entries(s, query, onlyReady);
    bodyEl.scrollTop = keepScroll ? top : 0;
  }

  function status(text) { $("#es-status").textContent = text; }

  /* --- editing ----------------------------------------------------------- */

  bodyEl.addEventListener("click", function (e) {
    var el = e.target.closest(".es-entry");
    if (!el) return;
    var id = el.dataset.id;
    var entry = model.catalog[id];
    var option = e.target.closest("button[data-act=option]");
    if (option) {
      model.choose(id, parseInt(option.dataset.place, 10));
      status(model.chosen(id) ? entry.name + " → " + model.chosen(id) : "Option de " + entry.name + " oubliée.");
      return;
    }
    var from = model.toggle(focusId, id);
    if (from === focusId) status(entry.name + " retiré.");
    else if (from) status(entry.name + " déplacé depuis le focus " + lineNumber(from) +
                          " (" + (ctx.focusName(from) || from) + ").");
    else status(entry.name + " prévu ici.");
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

  $("#es-prev").addEventListener("click", function () { go(-1); });
  $("#es-next").addEventListener("click", function () { go(1); });
  $("#es-close").addEventListener("click", function () { dialog.close(); });
  $("#es-q").addEventListener("input", function () { renderScreen(true); });
  $("#es-ready").addEventListener("change", function () { renderScreen(true); });
  dialog.addEventListener("close", function () { focusId = null; });

  return {
    /* Opens the screen at a focus's date, on the tab of the first entry it plans. */
    open: function (id) {
      focusId = id;
      status("");
      var first = (ctx.state.events[id] || []).filter(function (entryId) {
        return model.catalog[entryId];
      })[0];
      if (first) tab = model.catalog[first].kind;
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
