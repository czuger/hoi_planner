/* The recruitment screen: the staff at one focus's date, drawn the way the game draws its
 * advisors, one tab per kind of staff, each post a row of who holds it then, above the
 * candidates.
 *
 * `staff.js` makes it once, handing it the plan's staff `model`. A click on a portrait hires
 * that member on the screen's focus (moving them there if another focus had them) or lets them
 * go; the edit goes through `model.toggle`, which calls `ctx.edited`, and the redraw that
 * follows comes back through `render`. The members are read off the hidden `#staff-list` rows.
 */

window.Planner.staffScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#staff-screen");
  var bodyEl = $("#ss-body");

  /* The country page's tables, by tab; a table not named here goes to the
     high command. */
  var POSTS = {
    gov: ["Political Advisors"],
    command: ["Theorists", "Chief of Army", "Chief of Navy", "Chief of Airforce", "Military High Command"],
    leaders: ["Field Marshals", "Generals", "Admirals"],
    industry: ["Industrial concerns"]
  };
  var FALLBACK_TAB = "command";

  function tabOf(post) {
    var found = Object.keys(POSTS).filter(function (key) { return POSTS[key].indexOf(post) !== -1; });
    return found[0] || FALLBACK_TAB;
  }

  var focusId = null;
  var tab = "gov";

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function lineNumber(id) { return ctx.state.plan.indexOf(id) + 1; }

  /* --- drawing ----------------------------------------------------------- */

  /* What a portrait says of itself at this focus: its class, a short note,
     whether it holds its post, and why it warns. */
  function standing(member, s) {
    var line = s.lineOf[member.id];
    var reason;
    if (line === focusId) {
      reason = model.hiredWhy(member.id, line);
      return { cls: "here" + (reason ? " broken" : ""), note: "recruté ici", reason: reason,
               inPost: true, tip: "Recruté à ce focus (cliquer pour le renvoyer)" };
    }
    if (line && s.before[member.id]) {
      reason = model.hiredWhy(member.id, line);
      return { cls: "done" + (reason ? " broken" : ""), note: "ligne " + lineNumber(line), reason: reason,
               inPost: true, tip: "Recruté au focus " + lineNumber(line) + " (cliquer pour le recruter ici)" };
    }
    if (line) {
      return { cls: "later", note: "ligne " + lineNumber(line) + " · " + (ctx.dateOf(line) || ""),
               reason: "", inPost: false,
               tip: "Recruté plus tard, au focus " + lineNumber(line) + " (cliquer pour l'avancer ici)" };
    }
    reason = model.why(member, s.done, s.planned);
    var from = reason ? model.hirableOn(member, s.planned) : null;
    return { cls: reason ? "locked" : "open", note: from ? "dès le " + from : "", reason: reason,
             inPost: false, tip: reason ? "" : "Disponible (cliquer pour le recruter ici)" };
  }

  function initials(name) {
    return name.split(/[\s-]+/).filter(function (part) {
      return /^[A-ZÀ-Ý]/.test(part);
    }).map(function (part) { return part[0]; }).slice(0, 2).join("") || name[0];
  }

  function portrait(member, s, query) {
    var st = standing(member, s);
    var title = [member.name + " — " + member.post, st.reason, st.tip].filter(Boolean).join("\n");
    var faded = query && member.search.indexOf(query) === -1;
    return '<div class="ss-member ' + st.cls + (faded ? " faded" : "") + '" data-id="' + esc(member.id) +
      '" title="' + esc(title) + '">' +
      (member.icon
        ? '<img src="' + esc(member.icon) + '" alt="" loading="lazy">'
        : '<span class="ss-blank">' + esc(initials(member.name)) + "</span>") +
      '<span class="tx"><span class="nm">' + esc(member.name) + "</span>" +
      (st.note ? '<span class="ss-note">' + esc(st.note) + "</span>" : "") + "</span>" +
      (st.reason ? '<span class="warn">' + (st.cls === "locked" ? "🔒" : "⚠") + "</span>" : "") +
      "</div>";
  }

  /* A post: who holds it at this date, then the others. */
  function post(name, members, s, query, onlyReady) {
    var holding = [], others = [];
    members.forEach(function (member) {
      var st = standing(member, s);
      if (st.inPost) holding.push(member);
      else if (!(onlyReady && st.cls === "locked")) others.push(member);
    });
    function draw(list) {
      return list.map(function (member) { return portrait(member, s, query); }).join("");
    }
    return '<section class="ss-post"><h3>' + esc(name) +
      '<span class="sub">' + (holding.length ? holding.length + " en poste" : "personne en poste") + "</span></h3>" +
      '<div class="ss-slots">' + (holding.length ? draw(holding) : '<span class="ss-vacant">poste vacant</span>') + "</div>" +
      (others.length ? '<div class="ss-pool">' + draw(others) + "</div>" : "") +
      "</section>";
  }

  function renderScreen(keepScroll) {
    var plan = ctx.state.plan;
    var index = plan.indexOf(focusId);
    var s = model.at(focusId);
    var query = $("#ss-q").value.trim().toLowerCase();
    var onlyReady = $("#ss-ready").checked;

    var icon = $("#ss-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#ss-focus").textContent = (index + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#ss-date").textContent = ctx.dateOf(focusId) || "";
    $("#ss-prev").disabled = index <= 0;
    $("#ss-next").disabled = index >= plan.length - 1;

    var posts = [], byPost = {}, here = {}, hits = {}, holding = 0;
    model.order.forEach(function (id) {
      var member = model.catalog[id];
      var key = tabOf(member.post);
      if (s.lineOf[id] === focusId) here[key] = (here[key] || 0) + 1;
      if (s.lineOf[id] && (s.lineOf[id] === focusId || s.before[id])) holding++;
      if (query && member.search.indexOf(query) !== -1) hits[key] = true;
      if (key !== tab) return;
      if (!byPost[member.post]) { byPost[member.post] = []; posts.push(member.post); }
      byPost[member.post].push(member);
    });
    var hiredHere = Object.keys(here).reduce(function (n, key) { return n + here[key]; }, 0);
    $("#ss-total").textContent = (hiredHere ? plural(hiredHere, "recruté ici", "recrutés ici") + " · " : "") +
      holding + " en poste à cette date";

    dialog.querySelectorAll(".ps-tab").forEach(function (button) {
      var key = button.dataset.tab;
      button.classList.toggle("on", key === tab);
      button.classList.toggle("changed", !!here[key]);
      button.classList.toggle("hit", !!hits[key]);
      button.querySelector(".count").textContent = here[key] || "";
    });

    var top = bodyEl.scrollTop;
    bodyEl.innerHTML = posts.length
      ? posts.map(function (name) { return post(name, byPost[name], s, query, onlyReady); }).join("")
      : '<div class="ps-empty">Personne à recruter ici.</div>';
    bodyEl.scrollTop = keepScroll ? top : 0;
  }

  function status(text) { $("#ss-status").textContent = text; }

  /* --- editing ----------------------------------------------------------- */

  bodyEl.addEventListener("click", function (e) {
    var el = e.target.closest(".ss-member");
    if (!el) return;
    var name = model.catalog[el.dataset.id].name;
    var from = model.toggle(focusId, el.dataset.id);
    if (from === focusId) status(name + " renvoyé.");
    else if (from) status(name + " déplacé depuis le focus " + lineNumber(from) +
                          " (" + (ctx.focusName(from) || from) + ").");
    else status(name + " recruté.");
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

  $("#ss-prev").addEventListener("click", function () { go(-1); });
  $("#ss-next").addEventListener("click", function () { go(1); });
  $("#ss-close").addEventListener("click", function () { dialog.close(); });
  $("#ss-q").addEventListener("input", function () { renderScreen(true); });
  $("#ss-ready").addEventListener("change", function () { renderScreen(true); });
  dialog.addEventListener("close", function () { focusId = null; });

  return {
    /* Opens the screen at a focus's date, on the tab of the first member it hires. */
    open: function (id) {
      focusId = id;
      status("");
      var first = (ctx.state.staff[id] || []).filter(function (memberId) {
        return model.catalog[memberId];
      })[0];
      if (first) tab = tabOf(model.catalog[first].post);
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
