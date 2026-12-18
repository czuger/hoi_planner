/* The research screen: the research tree at one focus's date, drawn the way the game draws it, one
 * tab per research area, its branches side by side and its years down the side, each technology a
 * box joined to what it needs.
 *
 * `technologies.js` makes it once, handing it the plan's research `model`. A click on a box
 * researches it on the screen's focus (moving it there if another focus had it) or takes it back;
 * the edit goes through `model.toggle`, which calls `ctx.edited`, and the redraw that follows
 * comes back through `render`. The boxes are read off the hidden `#tech-list` rows.
 */

window.Planner.technologyScreen = function (ctx, model) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var dialog = $("#tech-screen");
  var treeEl = $("#ts-tree");
  var designers = ctx.designers;
  var YEAR_COLUMN = 52, BRANCH_COLUMN = 172;

  /* The designers a technology of each area is offered first. */
  var DESIGNERS_FOR = {
    "Blindés": "Tank designers",
    "Aviation": "Aircraft designers",
    "Marine": "Ship designers",
    "Soutien naval": "Ship designers"
  };

  var tabs = [];
  var areaTabs = dialog.querySelectorAll(".ps-tab[data-tab]");
  var summaryTab = $("#ts-summary");
  areaTabs.forEach(function (button) { tabs.push(button.dataset.tab); });

  var focusId = null;
  var tab = tabs[0] || "";
  var summary = false;

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function lineNumber(id) { return ctx.state.plan.indexOf(id) + 1; }

  /* --- drawing ----------------------------------------------------------- */

  /* What a box says of itself at this focus: its class, a short note, and why it warns. */
  function standing(tech, s) {
    var line = s.lineOf[tech.id];
    var reason;
    if (line === focusId) {
      reason = model.plannedWhy(tech.id, focusId, s.through, s.planned, s.owned);
      return { cls: "here" + (reason ? " broken" : ""), note: "", reason: reason,
               tip: "Recherchée à ce focus (cliquer pour la retirer)" };
    }
    if (line && s.before[tech.id]) {
      return { cls: "done", note: "ligne " + lineNumber(line), reason: "",
               tip: "Recherchée au focus " + lineNumber(line) + " (cliquer pour la déplacer ici)" };
    }
    if (!line && s.owned[tech.id]) {
      return { cls: "base", note: "de base", reason: "",
               tip: "Acquise de base : l'Allemagne l'a en commençant en " + model.baseYear() };
    }
    if (line) {
      return { cls: "later", note: "ligne " + lineNumber(line) + " · " + (ctx.dateOf(line) || ""),
               reason: "", tip: "Recherchée plus tard, au focus " + lineNumber(line) +
               " (cliquer pour l'avancer ici)" };
    }
    reason = model.why(tech, s.through, s.planned);
    return { cls: reason ? "locked" : "open", note: tech.days ? tech.days + " j" : "", reason: reason,
             tip: reason ? "" : "Disponible (cliquer pour la rechercher ici)" };
  }

  function box(tech, s, query) {
    var st = standing(tech, s);
    var designer = s.lineOf[tech.id] ? model.designerOf(tech.id) : null;
    var title = [tech.name + (tech.days ? " — " + tech.days + " jours" : ""), st.reason, st.tip,
                 designer && st.cls.indexOf("here") === -1 ? "Concepteur : " + designer.name : ""]
      .filter(Boolean).join("\n");
    var faded = query && tech.search.indexOf(query) === -1;
    return '<div class="ts-tech ' + st.cls + (faded ? " faded" : "") + '" data-id="' + esc(tech.id) +
      '" title="' + esc(title) + '">' +
      (tech.icon ? '<img src="' + esc(tech.icon) + '" alt="" loading="lazy">' : '<span class="noicon"></span>') +
      '<span class="tx"><span class="nm">' + esc(tech.name) + "</span>" +
      (st.note ? '<span class="ts-note">' + esc(st.note) + "</span>" : "") +
      (st.cls.indexOf("here") === 0 ? designers.slot(designer, "+ concepteur") : "") +
      "</span>" +
      (st.reason ? '<span class="warn">' + (st.cls === "locked" ? "🔒" : "⚠") + "</span>" : "") +
      "</div>";
  }

  function unique(values) {
    return values.filter(function (v, i) { return values.indexOf(v) === i; });
  }

  /* The summary's columns are named after their area too, as they come from all of them. */
  function branchOf(t) { return summary ? t.domain + " · " + t.section : t.section; }

  /* The area's tree: one column per branch, one row per year, the undated ones last. The
     summary is the same tree, made of what this focus researches in every area. */
  function tree(s, query, secret) {
    var techs = model.order.map(function (id) { return model.catalog[id]; }).filter(function (t) {
      if (summary) return s.lineOf[t.id] === focusId;
      return t.domain === tab && (secret || t.year !== null || s.lineOf[t.id]);
    });
    if (!techs.length) {
      return '<div class="ps-empty">' + (summary ? "Rien de recherché à ce focus." :
        "Rien à rechercher dans ce domaine.") + "</div>";
    }
    var branches = unique(techs.map(branchOf));
    var years = unique(techs.map(function (t) { return t.year; })).sort(function (a, b) {
      return (a === null) - (b === null) || a - b;
    });
    var head = '<div class="ts-corner"></div>' + branches.map(function (b) {
      return '<div class="ts-branch" title="' + esc(b) + '">' + esc(b) + "</div>";
    }).join("");
    var rows = years.map(function (year) {
      return '<div class="ts-year">' + (year === null ? "—" : year) + "</div>" +
        branches.map(function (b) {
          return '<div class="ts-cell">' + techs.filter(function (t) {
            return branchOf(t) === b && t.year === year;
          }).map(function (t) { return box(t, s, query); }).join("") + "</div>";
        }).join("");
    }).join("");
    return '<div class="ts-canvas"><svg class="ts-links" aria-hidden="true"></svg>' +
      '<div class="ts-grid" style="grid-template-columns:' + YEAR_COLUMN + "px repeat(" +
      branches.length + "," + BRANCH_COLUMN + 'px)">' + head + rows + "</div></div>";
  }

  /* A curve from a prerequisite to what needs it: down when it comes in a later
     year, sideways within one. */
  function curve(a, b) {
    var m;
    if (b.top >= a.bottom - 1) {
      m = (a.bottom + b.top) / 2;
      return "M" + a.cx + " " + a.bottom + "C" + a.cx + " " + m + " " + b.cx + " " + m + " " + b.cx + " " + b.top;
    }
    var x1 = a.cx < b.cx ? a.right : a.left, x2 = a.cx < b.cx ? b.left : b.right;
    m = (x1 + x2) / 2;
    return "M" + x1 + " " + a.cy + "C" + m + " " + a.cy + " " + m + " " + b.cy + " " + x2 + " " + b.cy;
  }

  /* Joins each box to what it needs within the tab, once the boxes are laid out. */
  function drawLinks(s) {
    var canvas = treeEl.querySelector(".ts-canvas");
    if (!canvas) return;
    var svg = canvas.querySelector(".ts-links");
    var origin = canvas.getBoundingClientRect();
    var boxes = {};
    canvas.querySelectorAll(".ts-tech").forEach(function (el) {
      var r = el.getBoundingClientRect();
      boxes[el.dataset.id] = {
        left: r.left - origin.left, right: r.right - origin.left,
        top: r.top - origin.top, bottom: r.bottom - origin.top,
        cx: (r.left + r.right) / 2 - origin.left, cy: (r.top + r.bottom) / 2 - origin.top
      };
    });
    var paths = "";
    Object.keys(boxes).forEach(function (id) {
      model.catalog[id].requires.forEach(function (group) {
        group.forEach(function (from) {
          if (!boxes[from]) return;
          paths += '<path d="' + curve(boxes[from], boxes[id]) + '" class="' +
            (s.through[from] ? "met" : "") + (group.length > 1 ? " alt" : "") +
            '" data-from="' + esc(from) + '" data-to="' + esc(id) + '"/>';
        });
      });
    });
    svg.setAttribute("width", canvas.scrollWidth);
    svg.setAttribute("height", canvas.scrollHeight);
    svg.innerHTML = paths;
  }

  function renderScreen(keepScroll) {
    var plan = ctx.state.plan;
    var at = plan.indexOf(focusId);
    var s = model.at(focusId);
    var query = $("#ts-q").value.trim().toLowerCase();
    var secret = $("#ts-secret").checked;

    var icon = $("#ts-icon");
    var focus = document.querySelector('#focus-list .row[data-id="' + CSS.escape(focusId) + '"] img');
    icon.src = focus ? focus.getAttribute("src") : "";
    icon.hidden = !focus;
    $("#ts-focus").textContent = (at + 1) + ". " + (ctx.focusName(focusId) || focusId);
    $("#ts-date").textContent = ctx.dateOf(focusId) || "";
    $("#ts-prev").disabled = at <= 0;
    $("#ts-next").disabled = at >= plan.length - 1;

    var here = {}, hits = {}, acquired = 0, base = 0;
    model.order.forEach(function (id) {
      var tech = model.catalog[id];
      if (s.through[id]) acquired++;
      if (s.owned[id]) base++;
      if (s.lineOf[id] === focusId) here[tech.domain] = (here[tech.domain] || 0) + 1;
      if (query && tech.search.indexOf(query) !== -1 && (secret || tech.year !== null)) hits[tech.domain] = true;
    });
    var researchedHere = Object.keys(here).reduce(function (n, d) { return n + here[d]; }, 0);
    $("#ts-total").textContent = (researchedHere ? plural(researchedHere, "recherchée ici", "recherchées ici") + " · " : "") +
      plural(acquired, "acquise", "acquises") + " à cette date, dont " + base + " de base (" + model.baseYear() + ")";

    areaTabs.forEach(function (button) {
      var name = button.dataset.tab;
      button.classList.toggle("on", !summary && name === tab);
      button.classList.toggle("changed", !!here[name]);
      button.classList.toggle("hit", !!hits[name]);
      button.querySelector(".count").textContent = here[name] || "";
    });
    summaryTab.classList.toggle("on", summary);
    summaryTab.querySelector(".count").textContent = researchedHere || "";

    var top = treeEl.scrollTop, left = treeEl.scrollLeft;
    treeEl.innerHTML = tree(s, query, secret);
    drawLinks(s);
    if (keepScroll) { treeEl.scrollTop = top; treeEl.scrollLeft = left; }
    else { treeEl.scrollTop = 0; treeEl.scrollLeft = 0; }
  }

  function status(text) { $("#ts-status").textContent = text; }

  /* --- editing ----------------------------------------------------------- */

  treeEl.addEventListener("click", function (e) {
    var boxEl = e.target.closest(".ts-tech");
    if (!boxEl || e.target.closest(".mio-editor")) return;
    var id = boxEl.dataset.id;
    var slot = e.target.closest("button[data-act=designer]");
    if (slot) {
      designers.open(slot, ctx.state.designers[id] || null,
        function (designerId) { model.tag(id, designerId); },
        [DESIGNERS_FOR[model.catalog[id].domain] || "Materiel designers"], focusId);
      return;
    }
    var name = model.catalog[id].name;
    var s = model.at(focusId);
    if (s.owned[id] && !s.lineOf[id]) {
      status(name + " est déjà acquise de base.");
      return;
    }
    var from = model.toggle(focusId, id);
    if (from === focusId) status(name + " retirée.");
    else if (from) status(name + " déplacée depuis le focus " + (ctx.state.plan.indexOf(from) + 1) +
                          " (" + (ctx.focusName(from) || from) + ").");
    else status("");
  });

  /* Hovering a box lights up what it needs and what it opens. */
  var lit = null;
  treeEl.addEventListener("mouseover", function (e) {
    var boxEl = e.target.closest(".ts-tech");
    var id = boxEl ? boxEl.dataset.id : null;
    if (id === lit) return;
    clearLight();
    lit = id;
    if (!boxEl) return;
    treeEl.querySelectorAll(".ts-links path").forEach(function (path) {
      var other = path.dataset.from === id ? path.dataset.to : (path.dataset.to === id ? path.dataset.from : null);
      if (other === null) return;
      path.classList.add("hl");
      var otherEl = treeEl.querySelector('.ts-tech[data-id="' + CSS.escape(other) + '"]');
      if (otherEl) otherEl.classList.add("rel");
    });
  });
  treeEl.addEventListener("mouseleave", clearLight);

  function clearLight() {
    lit = null;
    treeEl.querySelectorAll(".hl,.rel").forEach(function (el) { el.classList.remove("hl", "rel"); });
  }

  areaTabs.forEach(function (button) {
    button.addEventListener("click", function () {
      tab = button.dataset.tab;
      summary = false;
      status("");
      renderScreen(false);
    });
  });
  summaryTab.addEventListener("click", function () {
    summary = true;
    status("");
    renderScreen(false);
  });

  function go(by) {
    var plan = ctx.state.plan;
    var next = plan[plan.indexOf(focusId) + by];
    if (next === undefined) return;
    focusId = next;
    status("");
    ctx.select(next);
  }

  $("#ts-prev").addEventListener("click", function () { go(-1); });
  $("#ts-next").addEventListener("click", function () { go(1); });
  $("#ts-close").addEventListener("click", function () { dialog.close(); });
  $("#ts-q").addEventListener("input", function () { renderScreen(true); });
  $("#ts-secret").addEventListener("change", function () { renderScreen(true); });
  dialog.addEventListener("close", function () { focusId = null; });

  return {
    /* Opens the screen at a focus's date, on the area of the first technology it researches. */
    open: function (id) {
      focusId = id;
      status("");
      var first = (ctx.state.technologies[id] || []).filter(function (techId) {
        return model.catalog[techId];
      })[0];
      if (first) tab = model.catalog[first].domain;
      if (!dialog.open) dialog.showModal();
      renderScreen(false);
      var here = treeEl.querySelector(".ts-tech.here");
      if (here) here.scrollIntoView({ block: "nearest", inline: "nearest" });
    },

    /* Draws the screen again after an edit, or closes it if its focus has left the plan. */
    render: function () {
      if (!dialog.open || focusId === null) return;
      if (ctx.state.plan.indexOf(focusId) === -1) { dialog.close(); return; }
      renderScreen(true);
    }
  };
};
