/* The planner's browser half: the focus catalog, and the plan.
 *
 * The catalogs are already in the page, so nothing here fetches them: filtering hides rows, and
 * clicking one moves its id in or out of the plan. Only the plan travels, as JSON. The plan is
 * one line per focus, and the technologies, the staff, the production lines, the construction
 * projects, the doctrines, the events and decisions and the comments attached to it fill the
 * line's other seven columns: those are drawn by `technologies.js`, `staff.js`, `production.js`,
 * `construction.js`, `doctrines.js`, `events.js` and `comments.js`, which edit their own maps of `state` and are handed the rest through `ctx`.
 *
 * What a focus allows, its term and its completion date are computed here as well as in
 * `src/domain/`. That is on purpose: dragging has to re-date the whole list on every pointer
 * move, and a round trip per frame would make the drag feel dead. The server's copy stays the
 * authority for anything it answers itself (the exported file). Change the rule in one and
 * change it in the other.
 *
 * Every edit is written back to the draft (/api/draft) on a short timer, and the page comes
 * down with it already in hand. A plan also leaves as a file and comes back from one, and
 * neither is written here: the format is the server's (`src/domain/plan_file.rs`).
 */

(function () {
  "use strict";

  var script = document.currentScript;
  var PLANS_URL = script.dataset.plansUrl;
  var DRAFT_URL = script.dataset.draftUrl;
  var EXPORT_URL = script.dataset.exportUrl;
  var IMPORT_URL = script.dataset.importUrl;
  var TEXT_URL = script.dataset.textUrl;
  var DEFAULT_DAYS = parseInt(script.dataset.defaultDays, 10) || 35;
  var SHORT_DAYS = parseInt(script.dataset.shortDays, 10) || 14;
  var LONG_DAYS = parseInt(script.dataset.longDays, 10) || 70;
  var MONTHS = Planner.months;

  var request = Planner.request, esc = Planner.esc, say = Planner.say;
  var taken = Planner.taken, unmet = Planner.unmet, clashes = Planner.clashes;

  var $ = function (sel) { return document.querySelector(sel); };
  var state = {
    plan: [],           // focus ids, in order
    terms: {},          // focus id -> days, only for the focuses that differ
    technologies: {},   // focus id -> technology ids
    staff: {},          // focus id -> staff ids
    designers: {},      // technology id -> the staff id of the designer it is meant for
    comments: {},       // focus id -> comment ids, which only this page knows
    commentText: {},    // comment id -> text
    production: {},     // focus id -> [{line, equipment, factories, designer}], what it changes
    construction: {},   // focus id -> [{project, building, state, levels, factories}], what it changes
    designs: {},        // focus id -> [{design, kind, name, chassis, modules, engine_level, armor_level}]
    doctrines: {},      // focus id -> doctrine ids
    events: {},         // focus id -> event and decision ids
    eventOptions: {}    // event id -> the place, from 0, of the option it is meant to take
  };
  var catalog = {};     // focus id -> {name, icon}, read off the rendered rows
  var dates = {};       // focus id -> when it completes, as the lines write it
  var selected = null;  // the line highlighted: the last one added, clicked or shown on a screen
  var currentId = null; // the saved plan being edited, if any
  var listEl = $("#focus-list");
  var linesEl = $("#lines");

  // Each focus's description and effects, {focus id: {description, effects}}.
  var texts = JSON.parse($("#focus-texts").dataset.texts || "{}");

  listEl.querySelectorAll(".row").forEach(function (row) {
    catalog[row.dataset.id] = {
      name: row.querySelector(".nm").textContent,
      icon: row.querySelector("img").getAttribute("src"),
      // Groups of focus ids: each group needs one of its focuses taken first.
      requires: JSON.parse(row.dataset.requires || "[]"),
      excludes: JSON.parse(row.dataset.excludes || "[]")
    };
  });

  /* --- what a focus depends on ------------------------------------------- */

  function names(ids) {
    return ids.map(function (id) {
      return catalog[id] ? catalog[id].name : id;
    }).join(", ");
  }

  /* Why a focus cannot be taken here, in words — the title of its warning. */
  function why(focus, planned) {
    var missing = unmet(focus, planned).map(function (group) {
      return (group.length > 1 ? "l'un de " : "") + names(group);
    });
    var reasons = [];
    if (missing.length) reasons.push("Nécessite " + missing.join(", et "));
    if (clashes(focus, planned).length) {
      reasons.push("Exclu par " + names(clashes(focus, planned)));
    }
    return reasons.join(". ");
  }

  /* --- dates ------------------------------------------------------------- */

  /* Built from components rather than by parsing the ISO string: `new
   * Date("1936-01-01")` is UTC midnight, which renders as the 31st of December
   * in any negative-offset timezone. */
  function startDate() {
    var parts = ($("#start").value || "1936-01-01").split("-").map(Number);
    return new Date(parts[0], parts[1] - 1, parts[2]);
  }
  function addDays(base, n) {
    return new Date(base.getFullYear(), base.getMonth(), base.getDate() + n);
  }
  function fmt(d) {
    return d.getDate() + " " + MONTHS[d.getMonth()] + " " + d.getFullYear();
  }
  function daysPerFocus() {
    return Math.max(1, parseInt($("#days").value, 10) || DEFAULT_DAYS);
  }
  /* What one focus costs: its own term if it has been marked, the plan's
     otherwise. `terms` never holds the default, so unmarking is a delete. */
  function termOf(id) {
    return state.terms[id] || daysPerFocus();
  }

  /* --- drawing ----------------------------------------------------------- */

  function renderList() {
    var q = $("#focus-q").value.trim().toLowerCase();
    var branch = $("#focus-branch").value;
    var hide = $("#focus-hide").checked;
    var onlyReady = $("#focus-ready").checked;
    var planned = taken(state.plan);
    var shown = 0;

    listEl.querySelectorAll(".row").forEach(function (row) {
      var id = row.dataset.id;
      var picked = !!planned[id];
      // A focus already in the plan stays listed even if something it needs was
      // taken back out: it is the plan panel's warning to answer, not a reason
      // to make the row disappear from under the pointer.
      var reason = picked ? "" : why(catalog[id], planned);
      var match = (!q || row.dataset.name.indexOf(q) !== -1) &&
                  (!branch || row.dataset.section === branch) &&
                  !(hide && picked) &&
                  !(onlyReady && reason);
      row.classList.toggle("hidden", !match);
      row.classList.toggle("picked", picked);
      row.classList.toggle("locked", !!reason);
      row.dataset.why = reason;
      row.querySelector(".add").textContent = picked ? "✓" : (reason ? "🔒" : "+");
      if (match) shown++;
    });

    // A branch heading with nothing left under it is noise.
    listEl.querySelectorAll(".branch").forEach(function (head) {
      var any = listEl.querySelector(
        '.row[data-section="' + CSS.escape(head.dataset.section) + '"]:not(.hidden)');
      head.classList.toggle("hidden", !any);
    });

    $("#focus-count").textContent = shown + "/" + Object.keys(catalog).length;
  }

  /* One line per focus: the focus itself, then six cells the panes fill. Also
     dates every focus, for the panes and the total. */
  function renderLines() {
    var days = daysPerFocus();
    var start = startDate();
    dates = {};

    if (!state.plan.length) {
      linesEl.innerHTML = '<div class="empty">Cliquez sur un focus à gauche pour l\'ajouter.</div>';
      return { days: 0, end: start, broken: 0 };
    }

    // Running total rather than `(i + 1) * days`: the terms differ, so a focus
    // completes when everything before it is done plus its own.
    var elapsed = 0;
    // What has been taken by the time this line comes up. A prerequisite has to
    // be *earlier* in the plan, so dragging one below what needs it breaks the
    // order — which is what the warning on the line says.
    var before = Object.create(null);
    var broken = 0;

    linesEl.innerHTML = state.plan.map(function (id, i) {
      var focus = catalog[id];
      if (!focus) return "";
      elapsed += termOf(id);
      dates[id] = fmt(addDays(start, elapsed));
      var reason = why(focus, before);
      before[id] = true;
      if (reason) broken++;
      return '<div class="line' + (reason ? " broken" : "") + (id === selected ? " selected" : "") +
        '" data-focus="' + esc(id) + '">' +
        '<div class="lfocus" draggable="true">' +
        '<span class="grip">⣿</span>' +
        '<span class="idx">' + (i + 1) + "</span>" +
        '<img src="' + esc(focus.icon) + '" alt="" loading="lazy">' +
        '<span class="nm">' + esc(focus.name) + "</span>" +
        (reason ? Planner.warn(reason) : "") +
        term(id, days) +
        '<span class="day">' + dates[id] + "</span>" +
        '<button data-act="rm" title="Retirer">✕</button></div>' +
        '<div class="attached techs"></div>' +
        '<div class="attached staff"></div>' +
        '<div class="attached prod"></div>' +
        '<div class="attached cons"></div>' +
        '<div class="attached doct"></div>' +
        '<div class="attached events"></div>' +
        '<div class="attached comments"></div></div>';
    }).join("");

    return { days: elapsed, end: addDays(start, elapsed), broken: broken };
  }

  /* The three lengths a focus can take, as one picker showing which is in force.
     Clearer than a pair of +/- buttons, because it says what it is choosing: the
     middle button is the plan's own `days`, so it stays honest if that changes. */
  function term(id, days) {
    var chosen = termOf(id);
    // De-duplicated, because the plan's own `days` can be typed to 14 or 70 and
    // two buttons for one length would both claim to be the chosen one.
    var choices = [SHORT_DAYS, days, LONG_DAYS].filter(function (n, i, all) {
      return all.indexOf(n) === i;
    });
    return '<span class="len">' + choices.map(function (n) {
      // The default is the absence of a mark, so its button clears one.
      var value = n === days ? 0 : n;
      return '<button data-act="len" data-days="' + value + '"' +
             (n === chosen ? ' class="on"' : "") +
             ' title="' + n + ' jours">' + n + "</button>";
    }).join("") + "</span>";
  }

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function render() {
    renderList();
    var focuses = renderLines();
    var techs = techPane.render();
    var hired = staffPane.render();
    var made = productionPane.render();
    designPane.render();
    var built = constructionPane.render();
    var doctrines = doctrinePane.render();
    var happenings = eventPane.render();
    var notes = commentPane.render();
    var broken = focuses.broken + techs.broken + hired.broken + made.broken +
      doctrines.broken + happenings.broken;
    $("#total").textContent = state.plan.length + " focus" +
      (state.plan.length ? " · " + focuses.days + " jours · fin le " + fmt(focuses.end) : "") +
      " · " + plural(techs.count, "technologie", "technologies") +
      " · " + plural(hired.count, "recruté", "recrutés") +
      (made.count ? " · " + made.total : "") +
      (built.total ? " · " + built.total : "") +
      (doctrines.count ? " · " + plural(doctrines.count, "doctrine", "doctrines") : "") +
      (happenings.count ? " · " + plural(happenings.count, "événement ou décision", "événements et décisions") : "") +
      (notes.count ? " · " + plural(notes.count, "commentaire", "commentaires") : "") +
      (broken ? " · " + broken + " dans le désordre" : "");
  }

  /* --- keeping the plan --------------------------------------------------- */

  /* A plan from before designers left the staff may hire some on its lines. */
  function withoutDesigners(staff) {
    Object.keys(staff).forEach(function (focusId) {
      staff[focusId] = staff[focusId].filter(function (id) { return !ctx.designers.has(id); });
    });
    return staff;
  }

  /* The panel, out of a stored plan: the draft on load, a saved plan when one is
     picked out of the dropdown. A field the plan does not carry is left as it is
     rather than blanked, so a draft written before `start` existed still opens. */
  function apply(stored) {
    state.plan = stored.focus_ids || [];
    state.terms = stored.focus_days || {};
    state.technologies = stored.focus_technologies || {};
    state.staff = withoutDesigners(stored.focus_staff || {});
    state.designers = stored.technology_designers || {};
    commentPane.load(stored.focus_comments || {});
    designPane.load(stored.focus_designs || {});
    productionPane.load(stored.focus_production || {});
    constructionPane.load(stored.focus_construction || {});
    state.doctrines = stored.focus_doctrines || {};
    state.events = stored.focus_events || {};
    state.eventOptions = stored.event_options || {};
    selected = state.plan.length ? state.plan[state.plan.length - 1] : null;
    $("#name").value = stored.name || "";
    $("#start").value = stored.start_date || $("#start").value;
    $("#days").value = stored.days_per_focus || DEFAULT_DAYS;
  }

  /* What the plan is, in the shape both routes take. */
  function panel() {
    return {
      name: $("#name").value.trim(),
      focus_ids: state.plan,
      start_date: $("#start").value,
      days_per_focus: daysPerFocus(),
      focus_days: state.terms,
      focus_technologies: state.technologies,
      focus_staff: state.staff,
      focus_comments: commentPane.stored(),
      technology_designers: state.designers,
      focus_production: productionPane.stored(),
      focus_construction: constructionPane.stored(),
      focus_designs: designPane.stored(),
      focus_doctrines: state.doctrines,
      focus_events: state.events,
      event_options: state.eventOptions
    };
  }

  var drafts = Planner.draftWriter(DRAFT_URL, panel);
  var later = drafts.later;
  function edited() { render(); later(); }

  var ctx = {
    state: state,
    say: say,
    edited: edited,
    selectedFocus: function () { return selected; },
    select: function (id) { selected = id; render(); },
    dateOf: function (id) { return dates[id] || null; },
    focusName: function (id) { return catalog[id] ? catalog[id].name : null; },
    startYear: function () { return startDate().getFullYear(); }
  };
  ctx.designers = Planner.designerPicker(ctx);
  var techPane = Planner.technologyPane(ctx);
  ctx.technologies = techPane;
  var staffPane = Planner.staffPane(ctx);
  var designPane = Planner.designPane(ctx);
  ctx.designs = designPane;
  var productionPane = Planner.productionPane(ctx);
  var constructionPane = Planner.constructionPane(ctx);
  var doctrinePane = Planner.doctrinePane(ctx);
  var eventPane = Planner.eventPane(ctx);
  var commentPane = Planner.commentPane(ctx);

  /* --- the catalog and the plan panel ------------------------------------ */

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row) return;
    var i = state.plan.indexOf(row.dataset.id);
    if (i === -1) {
      state.plan.push(row.dataset.id);
      selected = row.dataset.id;
    } else {
      drop(i);
    }
    edited();
  });

  /* A focus taken out of the plan takes its term with it: leaving the mark
     behind would silently re-apply it if the focus were added again. Its
     technologies, its staff, its production lines and projects, its doctrines, its events
     and decisions and its comments go too, as they have no date (or no line)
     without it, and that is said out loud as removing a focus from the catalog
     takes them unseen. */
  function drop(i) {
    var id = state.plan[i];
    var lost = [];
    var techs = (state.technologies[id] || []).length;
    var members = (state.staff[id] || []).length;
    var notes = (state.comments[id] || []).length;
    var made = productionPane.changesOn(id);
    var designed = designPane.changesOn(id);
    var built = constructionPane.changesOn(id);
    var doctrines = (state.doctrines[id] || []).length;
    var happenings = (state.events[id] || []).length;
    if (techs) lost.push(techs + " technologie(s)");
    if (members) lost.push(members + " membre(s) de l'état-major");
    if (made) lost.push(made + " modification(s) de production");
    if (designed) lost.push(designed + " conception(s) de char");
    if (built) lost.push(built + " modification(s) de construction");
    if (doctrines) lost.push(doctrines + " doctrine(s)");
    if (happenings) lost.push(happenings + " événement(s) ou décision(s)");
    if (notes) lost.push(notes + " commentaire(s)");
    delete state.terms[id];
    delete state.technologies[id];
    delete state.staff[id];
    delete state.comments[id];
    delete state.production[id];
    delete state.construction[id];
    delete state.designs[id];
    delete state.doctrines[id];
    delete state.events[id];
    state.plan.splice(i, 1);
    // The selection moves up a line, or to the last one when the first goes.
    if (selected === id) selected = state.plan[Math.max(0, i - 1)] || null;
    if (lost.length) {
      var said = lost.length > 1 ? lost.slice(0, -1).join(", ") + " et " + lost[lost.length - 1] : lost[0];
      say(said + " retiré(s) avec ce focus.", true);
    }
  }

  linesEl.addEventListener("click", function (e) {
    // The chips and the comment cell's buttons and editor belong to their pane;
    // selecting the line would redraw it from under an open editor.
    if (e.target.closest(".chip, .comments button, .note-editor")) return;
    var line = e.target.closest(".line");
    if (!line) return;
    var id = line.dataset.focus;
    var btn = e.target.closest(".lfocus button");

    if (!btn) {
      selected = id;
      render();
      return;
    }
    if (btn.dataset.act === "rm") {
      drop(state.plan.indexOf(id));
    } else if (btn.dataset.act === "len") {
      var days = parseInt(btn.dataset.days, 10);
      if (days) state.terms[id] = days; else delete state.terms[id];
    } else {
      return;
    }
    edited();
  });

  ["#focus-q", "#focus-branch", "#focus-hide", "#focus-ready"].forEach(function (sel) {
    $(sel).addEventListener(sel === "#focus-q" ? "input" : "change", renderList);
  });
  // The dates move, and with them what is researched at the start and when a
  // member can be hired: everything is drawn again.
  $("#start").addEventListener("change", edited);
  $("#days").addEventListener("input", edited);
  // The name is part of the draft too, so a plan half-named survives a reload.
  $("#name").addEventListener("input", later);

  /* Start over: the panel, and the draft behind it. Nothing saved under a name
     is touched — those are the dropdown's, and Delete is what removes them. */
  $("#clear").addEventListener("click", function () {
    if (state.plan.length && !window.confirm("Vider le plan ? Les plans enregistrés ne sont pas touchés.")) return;
    state.plan = [];
    state.terms = {};
    state.technologies = {};
    state.staff = {};
    state.designers = {};
    state.comments = {};
    state.commentText = {};
    state.production = {};
    state.construction = {};
    state.designs = {};
    state.doctrines = {};
    state.events = {};
    state.eventOptions = {};
    selected = null;
    currentId = null;
    $("#saved").value = "";
    $("#name").value = "";
    render();
    // Before the DELETE, or a write already on the timer would put it all back.
    drafts.cancel();
    request(DRAFT_URL, { method: "DELETE" })
      .catch(function (error) { say(error.message, false); });
  });

  /* --- dragging ---------------------------------------------------------- */

  /* A line is dragged by its focus cell; the chips of the other six cells have
     their own drag (`Planner.dragChips`), each kept to its column. */
  var dragId = null, dropId = null, dropAfter = false;

  function clearMarks() {
    linesEl.querySelectorAll(".over-before,.over-after").forEach(function (n) {
      n.classList.remove("over-before", "over-after");
    });
  }

  /* --- a focus's text, shown when it is hovered ----------------------------- */

  // Lines past this many are counted rather than drawn: a few focuses run to hundreds.
  var MAX_EFFECT_LINES = 28;
  var HOVER_MS = 350;
  var hoverTimer = null;

  function fillFocusTip(el, id, reason) {
    var text = texts[id] || {};
    var effects = text.effects || [];
    var shown = effects.slice(0, MAX_EFFECT_LINES).map(function (line) {
      var depth = line.length - line.replace(/^ +/, "").length;
      return '<li style="margin-left:' + (depth / 2 * 14) + 'px">' + esc(line.trim()) + "</li>";
    }).join("");
    el.innerHTML = '<div class="tip-name">' + esc(catalog[id] ? catalog[id].name : id) + "</div>" +
      (reason ? '<div class="tip-why">🔒 ' + esc(reason) + "</div>" : "") +
      (text.description ? '<div class="tip-desc">' + esc(text.description) + "</div>" : "") +
      (shown ? '<ul class="tip-effects">' + shown + "</ul>" : "") +
      (effects.length > MAX_EFFECT_LINES
        ? '<div class="tip-more">… et ' + (effects.length - MAX_EFFECT_LINES) + " ligne(s) de plus</div>" : "");
  }

  /* The catalog's rows and a plan line's focus cell, but not its buttons nor its ⚠, which
     has a bubble of its own; anything else hides the bubble. */
  document.addEventListener("mouseover", function (e) {
    var host = e.target.closest ? e.target.closest("#focus-list .row, .lfocus") : null;
    if (host && host.matches(".lfocus") && e.target.closest("button, .len, .warn")) host = null;
    if (host && Planner.tip.owner() === host) return;
    clearTimeout(hoverTimer);
    Planner.tip.hide("focus");
    if (!host) return;
    var row = host.closest(".row");
    var id = row ? row.dataset.id : host.closest(".line").dataset.focus;
    var inCatalog = !!row;
    hoverTimer = setTimeout(function () {
      if (!host.isConnected) return;
      Planner.tip.show(host, "focus", function (el) {
        fillFocusTip(el, id, inCatalog ? row.dataset.why : "");
      }, inCatalog);
    }, HOVER_MS);
  });
  ["mousedown", "dragstart"].forEach(function (type) {
    document.addEventListener(type, function () {
      clearTimeout(hoverTimer);
      Planner.tip.hide("focus");
    }, true);
  });

  linesEl.addEventListener("dragstart", function (e) {
    var cell = e.target.closest(".lfocus");
    if (!cell) return;
    var line = cell.closest(".line");
    dragId = line.dataset.focus;
    line.classList.add("dragging");
    e.dataTransfer.effectAllowed = "move";
    e.dataTransfer.setData("text/plain", dragId);
  });

  linesEl.addEventListener("dragover", function (e) {
    if (dragId === null) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    clearMarks();
    var line = e.target.closest(".line");
    if (!line || line.dataset.focus === dragId) { dropId = null; return; }
    // Which half of the line the pointer is in decides whether the focus lands
    // above or below it.
    var box = line.getBoundingClientRect();
    dropAfter = (e.clientY - box.top) > box.height / 2;
    dropId = line.dataset.focus;
    line.classList.add(dropAfter ? "over-after" : "over-before");
  });

  linesEl.addEventListener("drop", function (e) {
    if (dragId === null) return;
    e.preventDefault();
    var plan = state.plan;
    if (dropId !== null && dropId !== dragId) {
      var moved = plan.splice(plan.indexOf(dragId), 1)[0];
      // Read the target's index after the removal, so it is the index the focus
      // is actually being inserted next to.
      plan.splice(plan.indexOf(dropId) + (dropAfter ? 1 : 0), 0, moved);
    }
    dragId = dropId = null;
    edited();
  });

  linesEl.addEventListener("dragend", function () {
    dragId = dropId = null;
    clearMarks();
    linesEl.querySelectorAll(".line.dragging").forEach(function (n) {
      n.classList.remove("dragging");
    });
  });

  /* --- saved plans ------------------------------------------------------- */

  $("#save").addEventListener("click", function () {
    var name = $("#name").value.trim();
    if (!name) { say("Donnez d'abord un nom au plan.", false); return; }

    request(PLANS_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(panel())
    }).then(function (body) {
      currentId = body.plan.id;
      say("Enregistré.", true);
      refreshSaved(currentId);
    }).catch(function (error) { say(error.message, false); });
  });

  $("#saved").addEventListener("change", function () {
    var id = $("#saved").value;
    if (!id) { currentId = null; return; }

    request(PLANS_URL + "/" + encodeURIComponent(id)).then(function (body) {
      currentId = body.plan.id;
      apply(body.plan);
      // The draft follows the panel: what is on screen is what a reload gives back.
      edited();
    }).catch(function (error) { say(error.message, false); });
  });

  $("#delete").addEventListener("click", function () {
    var id = $("#saved").value;
    if (!id) { say("Choisissez un plan enregistré à supprimer.", false); return; }
    if (!window.confirm("Supprimer ce plan ? C'est définitif.")) return;

    request(PLANS_URL + "/" + encodeURIComponent(id), { method: "DELETE" })
      .then(function () {
        currentId = null;
        say("Supprimé.", true);
        refreshSaved(null);
      }).catch(function (error) { say(error.message, false); });
  });

  /* Redraw the dropdown from the server rather than patching it by hand, so a
     save that overwrote a plan shows its new focus count. */
  function refreshSaved(selectId) {
    request(PLANS_URL).then(function (body) {
      var select = $("#saved");
      select.innerHTML = '<option value="">— plans enregistrés —</option>' +
        body.plans.map(function (p) {
          return '<option value="' + esc(p.id) + '">' + esc(p.name) +
                 " (" + (p.focus_ids || []).length + ")</option>";
        }).join("");
      select.value = selectId || "";
    }).catch(function () { /* the dropdown is stale, not broken */ });
  }

  /* --- a plan as a file --------------------------------------------------- */

  /* Hand a file to the browser. An <a download> clicked from script is what a
     Blob can be saved through; the object URL holds the file in memory until it
     is revoked, and revoking it in the same tick can beat the click. */
  function download(blob, filename) {
    var url = URL.createObjectURL(blob);
    var link = document.createElement("a");
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 0);
  }

  /* The name the server sent the file down under, so the download is called what
     the plan is called. `request()` is no use here: what comes back is a file,
     and only an error is JSON. */
  function filenameFrom(disposition) {
    var match = /filename="([^"]+)"/.exec(disposition || "");
    return match ? match[1] : "plan.hoi4plan.json";
  }

  $("#export").addEventListener("click", function () {
    if (!state.plan.length) { say("Rien à exporter pour l'instant.", false); return; }

    fetch(EXPORT_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(panel())
    }).then(function (response) {
      if (!response.ok) {
        return response.json().catch(function () { return {}; }).then(function (body) {
          throw new Error(body.error || "L'export a échoué.");
        });
      }
      var filename = filenameFrom(response.headers.get("Content-Disposition"));
      return response.blob().then(function (blob) {
        download(blob, filename);
        say(filename + " exporté.", true);
      });
    }).catch(function (error) { say(error.message, false); });
  });

  /* The plan as text, written by the server like the file's dates, shown in a
     box to be copied rather than saved. */
  $("#text").addEventListener("click", function () {
    if (!state.plan.length) { say("Rien à exporter pour l'instant.", false); return; }

    fetch(TEXT_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(panel())
    }).then(function (response) {
      if (!response.ok) {
        return response.json().catch(function () { return {}; }).then(function (body) {
          throw new Error(body.error || "L'export en texte a échoué.");
        });
      }
      return response.text().then(function (text) {
        var box = $("#plan-text");
        box.value = text;
        $("#text-status").textContent = "";
        $("#text-dialog").showModal();
        box.focus();
        box.select();
        box.scrollTop = 0;
      });
    }).catch(function (error) { say(error.message, false); });
  });

  /* The plan drawn with its icons, from the exported file, whose echo already names and dates
     everything the way the text does. */
  var summary = Planner.summaryDialog();
  $("#summary-button").addEventListener("click", function () {
    if (!state.plan.length) { say("Rien à résumer pour l'instant.", false); return; }

    request(EXPORT_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(panel())
    }).then(summary.show).catch(function (error) { say(error.message, false); });
  });

  /* The clipboard API wants a secure context, which a proxy serving plain http
     is not: the older command still copies a selection there. */
  $("#copy-text").addEventListener("click", function () {
    var box = $("#plan-text");
    var status = $("#text-status");
    function done(ok) {
      status.textContent = ok ? "Copié." : "Copie refusée par le navigateur : sélectionnez le texte et copiez-le.";
      status.className = "status " + (ok ? "ok" : "bad");
    }
    function fallback() {
      box.focus();
      box.select();
      var ok = false;
      try { ok = document.execCommand("copy"); } catch (error) { ok = false; }
      done(ok);
    }
    if (navigator.clipboard && window.isSecureContext) {
      navigator.clipboard.writeText(box.value).then(function () { done(true); }, fallback);
    } else {
      fallback();
    }
  });

  $("#import").addEventListener("click", function () {
    if (state.plan.length && !window.confirm("Remplacer le plan à l'écran par un fichier ?")) return;
    $("#file").click();
  });

  $("#file").addEventListener("change", function () {
    var file = this.files[0];
    // Cleared straight away: picking the same file twice in a row fires `change`
    // only if its value changed in between.
    this.value = "";
    if (!file) return;

    file.text().then(function (text) {
      var data;
      try {
        data = JSON.parse(text);
      } catch (error) {
        throw new Error("Ce fichier n'est pas du JSON.");
      }
      // The server owns the format: it says whether this is a plan file, and
      // hands back the plan in the shape the panel already draws.
      return request(IMPORT_URL, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(data)
      });
    }).then(function (body) {
      apply(body.plan);
      // It is a plan arriving, not one of the saved ones being edited: Save will
      // create it under whatever name comes with it.
      currentId = null;
      $("#saved").value = "";
      edited();
      var unknown = body.unknown || [];
      var unknownTechnologies = body.unknown_technologies || [];
      var unknownStaff = body.unknown_staff || [];
      var unknownEquipment = body.unknown_equipment || [];
      var unknownBuildings = body.unknown_buildings || [];
      var unknownStates = body.unknown_states || [];
      var unknownDoctrines = body.unknown_doctrines || [];
      var unknownEvents = body.unknown_events || [];
      var unknownModules = body.unknown_modules || [];
      if (unknown.length) {
        say("Importé — " + unknown.length + " focus absent(s) de ce catalogue : " + names(unknown), false);
      } else if (unknownTechnologies.length) {
        say("Importé — " + unknownTechnologies.length + " technologie(s) absente(s) de ce catalogue : " +
            unknownTechnologies.join(", "), false);
      } else if (unknownStaff.length) {
        say("Importé — " + unknownStaff.length + " membre(s) de l'état-major absent(s) de ce catalogue : " +
            unknownStaff.join(", "), false);
      } else if (unknownEquipment.length) {
        say("Importé — " + unknownEquipment.length + " équipement(s) absent(s) de ce catalogue : " +
            unknownEquipment.join(", "), false);
      } else if (unknownBuildings.length) {
        say("Importé — " + unknownBuildings.length + " bâtiment(s) absent(s) de ce catalogue : " +
            unknownBuildings.join(", "), false);
      } else if (unknownStates.length) {
        say("Importé — " + unknownStates.length + " État(s) absent(s) de ce catalogue : " +
            unknownStates.join(", "), false);
      } else if (unknownDoctrines.length) {
        say("Importé — " + unknownDoctrines.length + " doctrine(s) absente(s) de ce catalogue : " +
            unknownDoctrines.join(", "), false);
      } else if (unknownEvents.length) {
        say("Importé — " + unknownEvents.length + " événement(s) ou décision(s) absent(s) de ce catalogue : " +
            unknownEvents.join(", "), false);
      } else if (unknownModules.length) {
        say("Importé — " + unknownModules.length + " châssis ou module(s) de char absent(s) de ce catalogue : " +
            unknownModules.join(", "), false);
      } else {
        say(state.plan.length + " focus importés. Enregistrez le plan pour le garder.", true);
      }
    }).catch(function (error) { say(error.message, false); });
  });

  // Whatever was being built last time, before anything is drawn.
  apply(JSON.parse(script.dataset.draft || "{}") || {});
  render();
})();
