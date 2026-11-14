/* Production: its tab of the catalog, and its column of the plan.
 *
 * `app.js` owns the plan and calls `Planner.productionPane(ctx)` once. A production line is an
 * item, how many factories are set on it (dockyards for a hull), and the designer running it if
 * one is chosen; it starts on the date of the focus it is written on and nothing is computed from
 * it but the factories committed down the plan. An item can be produced on several lines, so,
 * as for comments, each line gets an id of its own on the page (`ctx.state.production`,
 * {focus id: [line ids]}, and `ctx.state.productionLine`, {line id: {equipment, factories,
 * designer}}); `load` makes them out of a stored plan and `stored` turns them back.
 *
 * An item is available on a line once the technology unlocking it is researched by then (planned
 * on that line or an earlier one, or counted as owned from the start: `ctx.technologies`). These
 * rules live only here.
 */

window.Planner.productionPane = function (ctx) {
  "use strict";

  var esc = Planner.esc;
  var $ = function (sel) { return document.querySelector(sel); };
  var listEl = $("#prod-list");
  var linesEl = $("#lines");
  var picker = ctx.designers;
  var MAX_FACTORIES = 500;
  var catalog = {};  // item id -> {name, icon, technology, domain, cost, naval}
  var counter = 0;

  /* The designers' table a line of this research area is offered first. */
  var DESIGNERS_FOR = {
    "Blindés": "Tank designers",
    "Aviation": "Aircraft designers",
    "Marine": "Ship designers"
  };

  listEl.querySelectorAll(".row").forEach(function (row) {
    var image = row.querySelector("img");
    catalog[row.dataset.id] = {
      name: row.querySelector(".nm").textContent,
      icon: image ? image.getAttribute("src") : "",
      technology: row.dataset.technology,
      domain: row.dataset.domain,
      cost: row.dataset.cost,
      naval: row.hasAttribute("data-naval")
    };
  });

  function attached() { return ctx.state.production; }
  function lineOf(id) { return ctx.state.productionLine[id]; }

  /* Gives a production line an id and remembers it. */
  function remember(line) {
    var id = "p" + (++counter);
    ctx.state.productionLine[id] = line;
    return id;
  }

  /* An item a lost catalog entry still names. */
  function itemOf(id) {
    return catalog[id] ||
      { name: id.replace(/_/g, " "), icon: "", technology: null, domain: "", cost: "", naval: false };
  }

  /* Why an item cannot be produced on a line yet, in words; empty when it can. */
  function why(item, researched) {
    if (!item.technology || researched[item.technology]) return "";
    return "Nécessite " + ctx.technologies.nameOf(item.technology);
  }

  function plural(n, one, many) { return n + " " + (n > 1 ? many : one); }

  function total(factories, dockyards) {
    var parts = [];
    if (factories) parts.push(plural(factories, "usine", "usines"));
    if (dockyards) parts.push(plural(dockyards, "chantier", "chantiers"));
    return parts.join(" · ");
  }

  /* --- drawing ----------------------------------------------------------- */

  function renderList() {
    var q = $("#prod-q").value.trim().toLowerCase();
    var domain = $("#prod-domain").value;
    var onlyReady = $("#prod-ready").checked;
    var researched = ctx.technologies.researchedThrough(ctx.selectedFocus());
    var shown = 0;

    listEl.querySelectorAll(".row").forEach(function (row) {
      var item = catalog[row.dataset.id];
      var reason = why(item, researched);
      var match = (!q || row.dataset.name.indexOf(q) !== -1) &&
                  (!domain || item.domain === domain) &&
                  !(onlyReady && reason);
      row.classList.toggle("hidden", !match);
      row.classList.toggle("locked", !!reason);
      row.title = reason || item.name + " — " + (item.naval ? "chantiers navals" : "usines militaires");
      row.querySelector(".add").textContent = reason ? "🔒" : "+";
      if (match) shown++;
    });

    // A heading with nothing left under it is noise.
    var head = null, used = false;
    function close() { if (head) head.classList.toggle("hidden", !used); used = false; }
    Array.prototype.forEach.call(listEl.children, function (el) {
      if (el.classList.contains("domain")) { close(); head = el; }
      else if (!el.classList.contains("hidden")) used = true;
    });
    close();

    $("#prod-count").textContent = shown + "/" + Object.keys(catalog).length;
  }

  function chip(id, reason) {
    var line = lineOf(id);
    var item = itemOf(line.equipment);
    var designer = picker.of(line.designer);
    var kind = item.naval ? "chantier(s) naval(s)" : "usine(s) militaire(s)";
    // No picture and the cost in the tooltip: the column is narrow, and the name
    // is what has to be read.
    var title = item.name + (item.cost ? " — coût " + item.cost + " par unité" : "");
    return '<div class="chip' + (reason ? " broken" : "") +
      '" draggable="true" data-id="' + esc(id) + '">' +
      '<button class="factories" data-act="factories" title="' + line.factories + " " + kind +
      ' (cliquer pour changer)">' + line.factories + (item.naval ? " ⚓" : " ⚙") + "</button>" +
      '<span class="nm" title="' + esc(title) + '">' + esc(item.name) + "</span>" +
      (reason ? '<span class="warn" title="' + esc(reason) + '">⚠</span>' : "") +
      picker.slot(designer) +
      '<button data-act="rm" title="Retirer">✕</button></div>';
  }

  /* Fills the production cell of every line, with the factories committed so
     far under it; says how many lines there are and what they take in all. */
  function renderCells() {
    var count = 0, broken = 0, factories = 0, dockyards = 0;

    linesEl.querySelectorAll(".line").forEach(function (lineEl) {
      var focusId = lineEl.dataset.focus;
      var researched = ctx.technologies.researchedThrough(focusId);
      var ids = attached()[focusId] || [];
      var chips = ids.map(function (id) {
        var line = lineOf(id);
        var item = itemOf(line.equipment);
        var reason = [why(item, researched), picker.why(picker.of(line.designer), focusId)]
          .filter(Boolean).join(". ");
        count++;
        if (reason) broken++;
        if (item.naval) dockyards += line.factories; else factories += line.factories;
        return chip(id, reason);
      }).join("");
      var sum = ids.length ? '<div class="prod-total" title="Engagés jusqu\'à cette ligne">Σ ' +
        total(factories, dockyards) + "</div>" : "";
      lineEl.querySelector(".prod").innerHTML = chips + sum;
    });

    return { count: count, broken: broken, total: total(factories, dockyards) };
  }

  /* --- editing ----------------------------------------------------------- */

  /* Puts a number box in place of a chip's factory count. Enter or leaving the
     box keeps it, Escape gives up. */
  function openFactories(button) {
    var chipEl = button.closest(".chip");
    var line = lineOf(chipEl.dataset.id);
    var box = document.createElement("input");
    box.type = "number";
    box.min = "1";
    box.max = String(MAX_FACTORIES);
    box.step = "1";
    box.className = "factories-editor";
    box.value = line.factories;
    chipEl.draggable = false;
    button.replaceWith(box);
    box.focus();
    box.select();

    var closed = false;
    function close(keep) {
      if (closed) return;
      closed = true;
      var n = parseInt(box.value, 10);
      if (keep && n >= 1) line.factories = Math.min(n, MAX_FACTORIES);
      ctx.edited();
    }
    box.addEventListener("keydown", function (e) {
      if (e.key === "Enter") { e.preventDefault(); close(true); }
      else if (e.key === "Escape") { e.preventDefault(); close(false); }
    });
    box.addEventListener("blur", function () { close(true); });
  }

  /* --- the catalog and the column ------------------------------------------ */

  listEl.addEventListener("click", function (e) {
    var row = e.target.closest(".row");
    if (!row) return;
    var focusId = ctx.selectedFocus();
    if (focusId === null) {
      ctx.say("Planifiez d'abord un focus : une ligne de production commence à sa date.", false);
      return;
    }
    var id = remember({ equipment: row.dataset.id, factories: 1, designer: null });
    attached()[focusId] = (attached()[focusId] || []).concat([id]);
    ctx.edited();
  });

  linesEl.addEventListener("click", function (e) {
    var button = e.target.closest(".prod .chip button");
    if (!button) return;
    var id = button.closest(".chip").dataset.id;
    if (button.dataset.act === "factories") {
      openFactories(button);
    } else if (button.dataset.act === "designer") {
      var line = lineOf(id);
      var post = DESIGNERS_FOR[itemOf(line.equipment).domain] || "Materiel designers";
      picker.open(button, line.designer, function (designerId) {
        line.designer = designerId;
      }, [post]);
    } else if (button.dataset.act === "rm") {
      Planner.detach(attached(), id);
      delete ctx.state.productionLine[id];
      ctx.edited();
    }
  });
  Planner.dragChips(linesEl, ".prod", attached, ctx.edited);

  ["#prod-q", "#prod-domain", "#prod-ready"].forEach(function (sel) {
    $(sel).addEventListener(sel === "#prod-q" ? "input" : "change", renderList);
  });

  return {
    /* Redraws the tab and the column; returns what the plan's total says. */
    render: function () {
      renderList();
      return renderCells();
    },

    /* The production lines of a stored plan, {focus id: [line]}, given their
       page ids. */
    load: function (byFocus) {
      ctx.state.production = {};
      ctx.state.productionLine = {};
      Object.keys(byFocus || {}).forEach(function (focusId) {
        var ids = (byFocus[focusId] || []).filter(function (line) {
          return line && typeof line.equipment === "string";
        }).map(function (line) {
          return remember({
            equipment: line.equipment,
            factories: Math.max(1, parseInt(line.factories, 10) || 1),
            designer: line.designer || null
          });
        });
        if (ids.length) ctx.state.production[focusId] = ids;
      });
    },

    /* The production lines as the plan stores them, {focus id: [line]}. */
    stored: function () {
      var byFocus = {};
      Object.keys(attached()).forEach(function (focusId) {
        var lines = attached()[focusId].map(lineOf).filter(Boolean).map(function (line) {
          var stored = { equipment: line.equipment, factories: line.factories };
          if (line.designer) stored.designer = line.designer;
          return stored;
        });
        if (lines.length) byFocus[focusId] = lines;
      });
      return byFocus;
    }
  };
};
