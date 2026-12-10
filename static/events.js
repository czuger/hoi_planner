/* Events and decisions: their tab of the catalog, and their column of the plan.
 *
 * `app.js` owns the plan and calls `Planner.eventPane(ctx)` once. What is edited here is
 * `ctx.state.events`, {focus id: [event or decision ids]}, what is meant to fire or be taken
 * from the focus's date, and `ctx.state.eventOptions`, {event id: option}, the place from 0 of
 * the option an event is meant to take: one is planned once, so the option is keyed by it, and
 * goes when it does.
 *
 * What an entry needs is focuses (the one that fires an event, or that a decision names): on a
 * line, it is available once each group is met by a focus on that line or an earlier one,
 * otherwise its chip warns, but it can still be planned. These rules live only here.
 */

window.Planner.eventPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var taken = Planner.taken, unmet = Planner.unmet;
  var $ = function (sel) { return document.querySelector(sel); };
  var listEl = $("#event-list");
  var linesEl = $("#lines");
  var catalog = {};  // id -> {name, icon, kind, section, cost, options, requires}

  listEl.querySelectorAll(".row").forEach(function (row) {
    var image = row.querySelector("img");
    catalog[row.dataset.id] = {
      name: row.querySelector(".nm").textContent,
      icon: image ? image.getAttribute("src") : "",
      kind: row.dataset.kind,
      section: row.dataset.section,
      cost: row.dataset.cost || "",
      options: JSON.parse(row.dataset.options || "[]"),
      requires: JSON.parse(row.dataset.requires || "[]")
    };
  });

  function attached() { return ctx.state.events; }
  function options() { return ctx.state.eventOptions; }

  /* An entry a lost catalog entry still names. */
  function entryOf(id) {
    return catalog[id] ||
      { name: id.replace(/_/g, " "), icon: "", kind: "event", section: "", cost: "", options: [], requires: [] };
  }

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

  /* Why an entry cannot come yet once `done` is, in words; empty when it can. */
  function why(entry, done) {
    var missing = unmet(entry, done).map(function (group) {
      return (group.length > 1 ? "l'un de " : "") + names(group);
    });
    if (!missing.length) return "";
    return (entry.kind === "decision" ? "Nécessite le focus " : "Déclenché par le focus ") +
      missing.join(", et ");
  }

  /* The date of the line where the last group is met, as for the staff; null when nothing is
     required or the plan never meets it. */
  function availableOn(entry) {
    var plan = ctx.state.plan;
    if (why(entry, taken(plan))) return null;
    var last = -1;
    entry.requires.forEach(function (group) {
      var first = Math.min.apply(null, group.map(function (id) {
        var at = plan.indexOf(id);
        return at === -1 ? Infinity : at;
      }));
      if (first !== Infinity && first > last) last = first;
    });
    return last === -1 ? null : ctx.dateOf(plan[last]);
  }

  function allPlanned() {
    return Object.keys(attached()).reduce(function (all, focusId) {
      return all.concat(attached()[focusId]);
    }, []);
  }

  /* An option goes with its event, and when the event no longer has it; one of an event
     this catalog does not have is kept, as the event is. */
  function pruneOptions() {
    var planned = taken(allPlanned());
    Object.keys(options()).forEach(function (id) {
      var place = options()[id];
      var lost = catalog[id] && !(place >= 0 && place < catalog[id].options.length);
      if (!planned[id] || lost) delete options()[id];
    });
  }

  function chosen(id) {
    var place = options()[id];
    return place === undefined ? null : entryOf(id).options[place];
  }

  /* --- drawing ----------------------------------------------------------- */

  function renderList() {
    var q = $("#event-q").value.trim().toLowerCase();
    var kind = $("#event-kind").value;
    var section = $("#event-section").value;
    var hide = $("#event-hide").checked;
    var onlyReady = $("#event-ready").checked;
    var planned = taken(allPlanned());
    var selected = ctx.selectedFocus();
    var done = selected === null ? taken([]) : doneThrough(selected);
    var shown = 0;

    listEl.querySelectorAll(".row").forEach(function (row) {
      var id = row.dataset.id;
      var entry = catalog[id];
      var picked = !!planned[id];
      // One already planned stays listed even if its line is too early: its chip says so.
      var reason = picked ? "" : why(entry, done);
      var on = availableOn(entry);
      var match = (!q || row.dataset.name.indexOf(q) !== -1) &&
                  (!kind || entry.kind === kind) &&
                  (!section || entry.section === section) &&
                  !(hide && picked) &&
                  !(onlyReady && reason);
      row.classList.toggle("hidden", !match);
      row.classList.toggle("picked", picked);
      row.classList.toggle("locked", !!reason);
      row.title = reason || tooltip(entry);
      row.querySelector(".facts").textContent = facts(entry, on);
      row.querySelector(".add").textContent = picked ? "✓" : (reason ? "🔒" : "+");
      if (match) shown++;
    });

    hideEmptyHeadings();
    $("#event-count").textContent = shown + "/" + Object.keys(catalog).length;
  }

  function tooltip(entry) {
    var lines = [entry.name];
    entry.options.forEach(function (option, i) { lines.push((i + 1) + ". " + option); });
    return lines.join("\n");
  }

  function facts(entry, on) {
    var parts = [];
    if (entry.cost) parts.push(entry.cost + " PP");
    if (on) parts.push("dès le " + on);
    return parts.join(" · ");
  }

  /* A section heading with nothing left under it is noise. */
  function hideEmptyHeadings() {
    var head = null, used = false;
    function close() { if (head) head.classList.toggle("hidden", !used); used = false; }
    Array.prototype.forEach.call(listEl.children, function (el) {
      if (el.classList.contains("post")) {
        close();
        head = el;
      } else if (!el.classList.contains("hidden")) {
        used = true;
      }
    });
    close();
  }

  /* An event's option: a small button until one is chosen, then its words on a line of
     their own; a decision has none, only its cost. */
  function optionSlot(id, entry) {
    if (entry.kind === "decision") {
      return '<span class="facts">décision' + (entry.cost ? " · " + esc(entry.cost) + " PP" : "") + "</span>";
    }
    if (!entry.options.length) return '<span class="facts">événement</span>';
    var option = chosen(id);
    return option
      ? '<button class="mio on" data-act="option" title="Option choisie : ' + esc(option) +
        ' (cliquer pour changer)">→ ' + esc(option) + "</button>"
      : '<button class="mio" data-act="option" title="Choisir l\'option à prendre">▾</button>';
  }

  function chip(id, reason) {
    var entry = entryOf(id);
    return '<div class="chip' + (reason ? " broken" : "") +
      '" draggable="true" data-id="' + esc(id) + '">' +
      (entry.icon ? '<img src="' + esc(entry.icon) + '" alt="" loading="lazy">' : "") +
      '<span class="nm" title="' + esc(tooltip(entry)) + '">' + esc(entry.name) + "</span>" +
      (reason ? '<span class="warn" title="' + esc(reason) + '">⚠</span>' : "") +
      optionSlot(id, entry) +
      '<button data-act="rm" title="Retirer">✕</button></div>';
  }

  /* Fills the event cell of every line; says how many there are. */
  function renderCells() {
    var count = 0, broken = 0;
    linesEl.querySelectorAll(".line").forEach(function (line) {
      var focusId = line.dataset.focus;
      var done = doneThrough(focusId);
      line.querySelector(".events").innerHTML = (attached()[focusId] || []).map(function (id) {
        var reason = why(entryOf(id), done);
        count++;
        if (reason) broken++;
        return chip(id, reason);
      }).join("");
    });
    return { count: count, broken: broken };
  }

  /* --- editing ----------------------------------------------------------- */

  /* Puts the event's options in place of its slot. Picking one keeps it, « — pas encore
     choisie — » clears it, Escape or leaving the list changes nothing. */
  function openOptions(button) {
    var chipEl = button.closest(".chip");
    var id = chipEl.dataset.id;
    var box = document.createElement("select");
    box.className = "mio-editor";
    box.innerHTML = '<option value="">— pas encore choisie —</option>' +
      entryOf(id).options.map(function (option, i) {
        return '<option value="' + i + '"' + (options()[id] === i ? " selected" : "") + ">" +
          esc(option) + "</option>";
      }).join("");
    // A list inside something draggable does not open in every browser.
    chipEl.draggable = false;
    button.replaceWith(box);
    box.focus();
    try { box.showPicker(); } catch (ignored) { /* focused is enough */ }

    var closed = false;
    function close() {
      if (closed) return;
      closed = true;
      ctx.edited();
    }
    box.addEventListener("change", function () {
      if (box.value === "") delete options()[id]; else options()[id] = parseInt(box.value, 10);
      close();
    });
    box.addEventListener("keydown", function (e) {
      if (e.key === "Escape") { e.preventDefault(); close(); }
    });
    box.addEventListener("blur", close);
  }

  /* --- the catalog and the column ------------------------------------------ */

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row) return;
    var id = row.dataset.id;
    var selected = ctx.selectedFocus();
    if (taken(allPlanned())[id]) {
      Planner.detach(attached(), id);
    } else if (selected === null) {
      ctx.say("Planifiez d'abord un focus : un événement ou une décision prend sa date.", false);
      return;
    } else {
      attached()[selected] = (attached()[selected] || []).concat([id]);
    }
    ctx.edited();
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".events .chip button");
    if (!button) return;
    if (button.dataset.act === "option") {
      openOptions(button);
    } else if (button.dataset.act === "rm") {
      Planner.detach(attached(), button.closest(".chip").dataset.id);
      ctx.edited();
    }
  });
  Planner.dragChips(linesEl, ".events", attached, ctx.edited);

  ["#event-q", "#event-kind", "#event-section", "#event-hide", "#event-ready"].forEach(function (sel) {
    $(sel).addEventListener(sel === "#event-q" ? "input" : "change", renderList);
  });

  return {
    /* Redraws the tab and the column; returns what the plan's total says. */
    render: function () {
      pruneOptions();
      renderList();
      return renderCells();
    }
  };
};
