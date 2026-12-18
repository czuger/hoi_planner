/* What the scripts of the planner share: talking to the server, keeping the draft, the two rules
 * a focus, a technology and a member of staff have in common, the chips attached to focus lines,
 * and the designers a technology or a production line is given. Loaded first. */

window.Planner = (function () {
  "use strict";

  // How long an edit sits before the draft is written. Long enough that holding
  // a key in the days box is one request, short enough to survive a stray reload.
  var SAVE_AFTER_MS = 400;

  function request(url, options) {
    return fetch(url, options).then(function (response) {
      return response.json().catch(function () { return {}; }).then(function (body) {
        if (!response.ok) throw new Error(body.error || "La requête a échoué.");
        return body;
      });
    });
  }

  // The months as the page writes its dates (`MONTHS` in `src/domain/plan_text.rs`).
  var months = ["janv.","févr.","mars","avr.","mai","juin","juil.","août","sept.","oct.","nov.","déc."];

  function esc(s) {
    return String(s).replace(/[&<>"]/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c];
    });
  }

  function say(message, ok) {
    var el = document.querySelector("#status");
    el.textContent = message;
    el.className = "status " + (ok ? "ok" : "bad");
    if (ok) setTimeout(function () { el.textContent = ""; }, 2500);
  }

  /* The ids of a plan as a lookup. Prototype-free, so a focus called "toString"
     could not answer true for a plan that does not hold it. */
  function taken(ids) {
    var set = Object.create(null);
    ids.forEach(function (id) { set[id] = true; });
    return set;
  }

  /* Mirrors Focus::unmet(): the prerequisite groups nothing in `planned`
     satisfies. A group is met as soon as one of its members is planned, which is
     what makes "requires one of the following" and "requires the following" the
     same test — the parser writes the second as one group per entry. */
  function unmet(entry, planned) {
    return (entry.requires || []).filter(function (group) {
      return !group.some(function (id) { return planned[id]; });
    });
  }

  /* Mirrors Focus::conflicts(): planned entries that rule this one out. */
  function clashes(entry, planned) {
    return (entry.excludes || []).filter(function (id) { return planned[id]; });
  }

  /* Writes the plan on screen to the draft, on a timer so that a drag or a held
     key is one request and not a dozen. Silent when it works: this happens on
     every edit, and a line saying so would drown out the messages that matter. */
  function draftWriter(url, panel) {
    var timer = null;
    var writing = Promise.resolve();
    var failed = false;

    function write(options) {
      timer = null;
      failed = false;
      var attempt = writing.catch(function () {}).then(function () {
        return request(url, Object.assign({
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(panel())
        }, options));
      });
      attempt.catch(function (error) {
        failed = true;
        say(error.message, false);
      });
      writing = attempt;
      return attempt;
    }

    // Leaving by the back button or closing the tab: nothing can wait for an
    // answer any more, so the browser is asked to finish the request on its own.
    window.addEventListener("pagehide", function () {
      if (timer !== null) { clearTimeout(timer); write({ keepalive: true }); }
    });

    return {
      later: function () {
        clearTimeout(timer);
        timer = setTimeout(write, SAVE_AFTER_MS);
      },
      /* Settles once what is on screen is stored, rejecting if it could not be. */
      flush: function () {
        if (timer !== null || failed) { clearTimeout(timer); return write(); }
        return writing;
      },
      cancel: function () { clearTimeout(timer); timer = null; }
    };
  }

  /* Takes an id off whichever focus carries it in `attached`, {focus id: [ids]},
     dropping a focus left with nothing. */
  function detach(attached, id) {
    Object.keys(attached).forEach(function (focusId) {
      attached[focusId] = attached[focusId].filter(function (other) { return other !== id; });
      if (!attached[focusId].length) delete attached[focusId];
    });
  }

  /* Lets the chips in the `cell` column of `linesEl` be dragged within a line and
     from one line to another, never into another column, moving their ids in the
     map `attachedMap()` returns (edited in place); `done` follows every drop. Each
     `.line` carries its focus id, each `.chip` its own id. A getter, as the panel
     swaps the maps for new ones when a plan is loaded. */
  function dragChips(linesEl, cell, attachedMap, done) {
    var dragId = null;
    var drop = null; // {focusId, beforeId}: where the chip lands, null beforeId being the end

    function clearMarks() {
      linesEl.querySelectorAll(".over,.over-before,.over-after").forEach(function (n) {
        n.classList.remove("over", "over-before", "over-after");
      });
    }

    linesEl.addEventListener("dragstart", function (e) {
      var chip = e.target.closest(cell + " .chip");
      if (!chip) return;
      dragId = chip.dataset.id;
      chip.classList.add("dragging");
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", dragId);
    });

    linesEl.addEventListener("dragover", function (e) {
      if (dragId === null) return;
      var line = e.target.closest(".line");
      if (!line) { drop = null; clearMarks(); return; }
      e.preventDefault();
      e.dataTransfer.dropEffect = "move";
      clearMarks();
      drop = { focusId: line.dataset.focus, beforeId: null };
      var target = line.querySelector(cell);
      var chip = e.target.closest(cell + " .chip");
      if (!chip || chip.dataset.id === dragId) { target.classList.add("over"); return; }
      // Which half of the chip the pointer is in decides which side it lands on.
      var box = chip.getBoundingClientRect();
      var after = (e.clientY - box.top) > box.height / 2;
      chip.classList.add(after ? "over-after" : "over-before");
      var next = after ? chip.nextElementSibling : chip;
      if (next && next.dataset.id === dragId) next = next.nextElementSibling;
      drop.beforeId = next ? next.dataset.id : null;
    });

    linesEl.addEventListener("drop", function (e) {
      if (dragId === null) return;
      e.preventDefault();
      if (drop) {
        var attached = attachedMap();
        detach(attached, dragId);
        var list = (attached[drop.focusId] || []).slice();
        // Read after the removal, so it is the index the chip is inserted next to.
        var at = drop.beforeId === null ? list.length : list.indexOf(drop.beforeId);
        list.splice(at === -1 ? list.length : at, 0, dragId);
        attached[drop.focusId] = list;
      }
      dragId = drop = null;
      done();
    });

    linesEl.addEventListener("dragend", function () {
      dragId = drop = null;
      clearMarks();
      linesEl.querySelectorAll(".dragging").forEach(function (n) {
        n.classList.remove("dragging");
      });
    });
  }

  /* Lets the running cards of a screen (`.ps-card[data-<attr>]`, not the stopped
     ones) be dragged by their `.ps-grip` and dropped on another, before or after
     it by which half the pointer is over: `move(id, targetId, after)`. */
  function dragCards(container, attr, move) {
    var dragged = null;
    var selector = ".ps-card[data-" + attr + "]:not(.stopped)";

    function dropTarget(e) {
      var cardEl = e.target.closest(selector);
      if (!dragged || !cardEl || cardEl.dataset[attr] === dragged) return null;
      var box = cardEl.getBoundingClientRect();
      return { el: cardEl, after: e.clientY > box.top + box.height / 2 };
    }

    function clearMarks() {
      container.querySelectorAll(".drop-before, .drop-after").forEach(function (el) {
        el.classList.remove("drop-before", "drop-after");
      });
    }

    container.addEventListener("dragstart", function (e) {
      var grip = e.target.closest(".ps-grip");
      if (!grip) return;
      var cardEl = grip.closest(".ps-card");
      dragged = cardEl.dataset[attr];
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", dragged);
      e.dataTransfer.setDragImage(cardEl, 20, 20);
      cardEl.classList.add("dragging");
    });

    container.addEventListener("dragover", function (e) {
      var target = dropTarget(e);
      clearMarks();
      if (!target) return;
      e.preventDefault();
      target.el.classList.add(target.after ? "drop-after" : "drop-before");
    });

    container.addEventListener("drop", function (e) {
      var target = dropTarget(e);
      if (!target) return;
      e.preventDefault();
      var from = dragged;
      dragged = null;
      move(from, target.el.dataset[attr], target.after);
    });

    container.addEventListener("dragend", function () {
      dragged = null;
      clearMarks();
      container.querySelectorAll(".dragging").forEach(function (el) { el.classList.remove("dragging"); });
    });
  }

  /* The grip a card is dragged by. */
  var GRIP = '<span class="ps-grip" draggable="true" title="Glisser pour réordonner">⠿</span>';

  /* The designers, read once off the hidden `#designer-list`: a technology is
     tagged with one, a production line run by one. Neither is a hire: it dates
     nothing, and only warns while the line does not meet the designer's own
     focus requirements, or the plan takes a focus that excludes it. */
  function designerPicker(ctx) {
    var catalog = {};  // staff id -> {name, icon, post, requires, excludes}, in page order
    document.querySelectorAll("#designer-list .row").forEach(function (row) {
      catalog[row.dataset.id] = {
        name: row.querySelector(".nm").textContent,
        icon: row.dataset.icon || "",
        post: row.dataset.post,
        requires: JSON.parse(row.dataset.requires || "[]"),
        excludes: JSON.parse(row.dataset.excludes || "[]")
      };
    });

    /* A designer by id, named from its id when the catalog has lost it. */
    function of(designerId) {
      if (!designerId) return null;
      return catalog[designerId] ||
        { name: designerId.replace(/_/g, " "), icon: "", requires: [], excludes: [] };
    }

    /* Most designer requirements run through branches the focus catalog does
       not carry: those are named after their id. */
    function focusNames(ids) {
      return ids.map(function (id) {
        return ctx.focusName(id) || id.replace(/_/g, " ");
      }).join(", ");
    }

    /* Why a designer cannot work on a line, in words; empty when it can. */
    function why(designer, focusId) {
      if (!designer) return "";
      var plan = ctx.state.plan;
      var done = taken(plan.slice(0, plan.indexOf(focusId) + 1));
      var missing = unmet(designer, done).map(function (group) {
        return (group.length > 1 ? "l'un de " : "") + focusNames(group);
      });
      var against = clashes(designer, taken(plan));
      var reasons = [];
      if (missing.length) reasons.push(designer.name + " nécessite le focus " + missing.join(", et "));
      if (against.length) reasons.push(designer.name + " est exclu par " + focusNames(against));
      return reasons.join(". ");
    }

    /* A small button until there is a designer, then its logo and name; `empty`
       is what the button says until then, 🏭 by default. */
    function slot(designer, empty) {
      var logo = designer && designer.icon
        ? '<img class="mio-icon" src="' + esc(designer.icon) + '" alt="" loading="lazy">'
        : "";
      return designer
        ? '<button class="mio on" data-act="designer" title="Concepteur : ' + esc(designer.name) +
          ' (cliquer pour changer)">' + logo + esc(designer.name) + "</button>"
        : '<button class="mio" data-act="designer" title="Associer à un concepteur">' +
          esc(empty || "🏭") + "</button>";
    }

    /* Every designer, grouped by post, the posts of `first` at the top; one this
       line cannot have yet is marked. */
    function options(current, focusId, first) {
      var groups = [], byPost = {};
      Object.keys(catalog).forEach(function (id) {
        var designer = catalog[id];
        if (!byPost[designer.post]) {
          byPost[designer.post] = [];
          groups.push(designer.post);
        }
        byPost[designer.post].push(
          '<option value="' + esc(id) + '"' + (id === current ? " selected" : "") + ">" +
          (why(designer, focusId) ? "🔒 " : "") + esc(designer.name) + "</option>");
      });
      var preferred = first || [];
      groups.sort(function (a, b) {
        return (preferred.indexOf(a) === -1) - (preferred.indexOf(b) === -1);
      });
      return '<option value="">— aucun —</option>' + groups.map(function (post) {
        return '<optgroup label="' + esc(post) + '">' + byPost[post].join("") + "</optgroup>";
      }).join("");
    }

    /* Puts the list of designers in place of a chip's slot, a production card's
       or a research box's, checked against `focusId` or else the chip's line. Picking one
       calls `pick` with its id, or null for none; Escape or leaving the list
       changes nothing. */
    function open(slotEl, current, pick, first, focusId) {
      var chip = slotEl.closest(".chip, .ps-card, .ts-tech");
      var box = document.createElement("select");
      box.className = "mio-editor";
      box.innerHTML = options(current, focusId || chip.closest(".line").dataset.focus, first);
      // A list inside something draggable does not open in every browser.
      chip.draggable = false;
      slotEl.replaceWith(box);
      box.focus();
      try { box.showPicker(); } catch (ignored) { /* focused is enough */ }

      var closed = false;
      function close() {
        if (closed) return;
        closed = true;
        ctx.edited();
      }
      box.addEventListener("change", function () {
        pick(box.value || null);
        close();
      });
      box.addEventListener("keydown", function (e) {
        if (e.key === "Escape") { e.preventDefault(); close(); }
      });
      box.addEventListener("blur", close);
    }

    return {
      of: of,
      why: why,
      slot: slot,
      open: open,
      /* Whether a staff id is a designer, which no line hires. */
      has: function (id) { return !!catalog[id]; }
    };
  }

  /* A ⚠ (or a 🔒) saying why: the reason shows the moment it is hovered, in a bubble of the
     page's own rather than the browser's slow tooltip, and in place of the box's own title. */
  function warn(reason, symbol) {
    return '<span class="warn" title="" data-tip="' + esc(reason) + '">' + (symbol || "⚠") + "</span>";
  }

  /* The one bubble of the page: `show` fills it for an element, places it beside or below
     it, and `hide` takes it down. Inside an open modal it goes in the dialog, as anything
     outside it is drawn below it. */
  var tip = { el: null, owner: null, kind: "" };

  function hideTip(kind) {
    if (!tip.el || (kind && tip.kind !== kind)) return;
    tip.el.remove();
    tip.el = null;
    tip.owner = null;
    tip.kind = "";
  }

  function showTip(owner, kind, fill, beside) {
    hideTip();
    tip.el = document.createElement("div");
    tip.el.className = "tip " + kind;
    tip.owner = owner;
    tip.kind = kind;
    fill(tip.el);
    (owner.closest("dialog[open]") || document.body).appendChild(tip.el);
    var at = owner.getBoundingClientRect();
    var width = tip.el.offsetWidth, height = tip.el.offsetHeight;
    var maxLeft = window.innerWidth - width - 8, maxTop = window.innerHeight - height - 8;
    var left, top;
    if (beside && at.right + 10 + width <= window.innerWidth) {
      left = at.right + 10;
      top = at.top;
    } else {
      left = at.left + at.width / 2 - width / 2;
      top = at.bottom + 6 + height > window.innerHeight ? at.top - height - 6 : at.bottom + 6;
    }
    tip.el.style.left = Math.max(8, Math.min(maxLeft, left)) + "px";
    tip.el.style.top = Math.max(8, Math.min(maxTop, top)) + "px";
  }

  document.addEventListener("mouseover", function (e) {
    var target = e.target.closest ? e.target.closest(".warn[data-tip]") : null;
    if (!target) { hideTip("warn"); return; }
    if (tip.owner === target || !target.dataset.tip) return;
    showTip(target, "warn", function (el) { el.textContent = target.dataset.tip; });
  });
  document.addEventListener("scroll", function () { hideTip(); }, true);


  return {
    request: request,
    esc: esc,
    months: months,
    say: say,
    taken: taken,
    unmet: unmet,
    clashes: clashes,
    draftWriter: draftWriter,
    detach: detach,
    dragChips: dragChips,
    dragCards: dragCards,
    grip: GRIP,
    designerPicker: designerPicker,
    warn: warn,
    tip: { show: showTip, hide: hideTip, owner: function () { return tip.owner; } }
  };
})();
