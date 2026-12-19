/* The plan as a summary: what the Text button says, drawn with the icons of the focuses,
 * technologies, staff, items, doctrines and events. It is drawn from the file the server
 * exports, whose readable echo already names and dates everything; the icons are looked up in
 * the catalogs the page already holds, so nothing else is fetched. */

Planner.summaryDialog = function () {
  "use strict";

  var esc = Planner.esc;
  var dialog = document.querySelector("#summary-dialog");
  var body = document.querySelector("#summary");
  var status = document.querySelector("#summary-status");
  var icons = null;

  /* Every icon the page holds, by kind and id; designers by name, as the echo names them. */
  function readIcons() {
    function byId(selector, src) {
      var map = Object.create(null);
      document.querySelectorAll(selector).forEach(function (row) {
        var icon = src(row);
        if (icon) map[row.dataset.id] = icon;
      });
      return map;
    }
    var fromData = function (row) { return row.dataset.icon; };
    var fromImg = function (row) { var img = row.querySelector("img"); return img && img.src; };
    var chassis = Object.create(null);
    try {
      ["#tank-designer", "#aircraft-designer", "#ship-designer"].forEach(function (selector) {
        var designer = JSON.parse(document.querySelector(selector).dataset.designer || "{}");
        (designer.chassis || designer.airframes || designer.hulls || []).forEach(function (c) { if (c.icon) chassis[c.id] = c.icon; });
      });
    } catch (error) { /* no chassis icons */ }
    var designers = Object.create(null);
    document.querySelectorAll("#designer-list .row").forEach(function (row) {
      if (row.dataset.icon) designers[row.querySelector(".nm").textContent.trim()] = row.dataset.icon;
    });
    return {
      focus: byId("#focus-list .row[data-id]", fromImg),
      tech: byId("#tech-list .row", fromData),
      staff: byId("#staff-list .row", fromData),
      item: byId("#prod-list .row", fromImg),
      building: byId("#cons-list .row", fromImg),
      doctrine: byId("#doct-list .row", fromData),
      event: byId("#event-list .row", fromData),
      chassis: chassis,
      designer: designers
    };
  }

  function date(iso) {
    var parts = String(iso || "").split("-").map(Number);
    if (parts.length !== 3 || parts.some(isNaN)) return iso || "";
    return parts[2] + " " + Planner.months[parts[1] - 1] + " " + parts[0];
  }

  function initials(name) {
    return name.split(/\s+/).filter(Boolean).slice(0, 2)
      .map(function (word) { return word.charAt(0); }).join("").toUpperCase();
  }

  /* An icon at a fixed size, so that pasted elsewhere it keeps its size without the stylesheet. */
  function icon(src, name, size) {
    if (!src) return '<span class="sum-noicon" style="width:' + size + "px;height:" + size + 'px">' +
      esc(initials(name || "")) + "</span>";
    return '<img src="' + esc(src) + '" alt="" width="' + size + '" height="' + size +
      '" loading="lazy">';
  }

  function item(src, name, extra) {
    return '<span class="sum-item">' + icon(src, name, 28) +
      '<span><span class="sum-nm">' + esc(name) + "</span>" +
      (extra ? ' <span class="sum-extra">' + extra + "</span>" : "") + "</span></span>";
  }

  function designer(name) {
    if (!name) return "";
    var logo = icons.designer[name];
    return (logo ? icon(logo, name, 16) + " " : "") + esc(name);
  }

  function factories(count, naval) {
    var word = naval ? "chantier" : "usine";
    return count + " " + word + (count > 1 ? "s" : "");
  }

  /* What a focus does to a line, in the words of the text export. */
  function production(line) {
    var src = icons.item[line.id];
    if (line.change === "stopped") {
      return item(src, line.name, '<span class="sum-stop">arrêtée</span>');
    }
    if (line.change === "new") {
      return item(src, line.name, '<span class="sum-new">nouvelle</span> ' +
        factories(line.factories, line.naval) +
        (line.designer ? " · " + designer(line.designer) : ""));
    }
    var parts = [];
    if (line.factories_before != null) {
      parts.push(line.factories_before + " → " + factories(line.factories, line.naval));
    }
    if (line.designer_changed) {
      parts.push(line.designer ? "concepteur " + designer(line.designer) : "sans concepteur");
    }
    var name = line.name_before ? line.name_before + " → " + line.name : line.name;
    return item(src, name, parts.join(" · "));
  }

  /* What a focus does to a construction project, in the words of the text export. */
  function construction(project) {
    var src = icons.building[project.id];
    var times = project.levels > 1 ? " ×" + project.levels : "";
    var civil = function (n) { return n + " usine" + (n > 1 ? "s" : "") + " civile" + (n > 1 ? "s" : ""); };
    if (project.change === "stopped") {
      return item(src, project.name + " (" + project.state + ")", '<span class="sum-stop">arrêtée</span>');
    }
    if (project.change === "new") {
      return item(src, project.name + times + " (" + project.state + ")",
        '<span class="sum-new">nouvelle</span> ' + civil(project.factories));
    }
    var parts = [];
    if (project.state_before != null) parts.push(esc(project.state_before) + " → " + esc(project.state));
    if (project.levels_before != null) parts.push("×" + project.levels_before + " → ×" + project.levels);
    if (project.factories_before != null) parts.push(project.factories_before + " → " + civil(project.factories));
    return item(src, project.name + " (" + project.state + ")", parts.join(" · "));
  }

  function section(emoji, label, items) {
    if (!items.length) return "";
    return '<div class="sum-sec"><span class="sum-label" title="' + esc(label) + '">' +
      emoji + " " + esc(label) + '</span><div class="sum-items">' + items.join("") +
      "</div></div>";
  }

  function focusBlock(row, daysPerFocus) {
    var events = row.events || [];
    function ofKind(kind) {
      return events.filter(function (event) { return event.kind === kind; }).map(function (event) {
        return item(icons.event[event.id], event.name,
          event.option ? "→ « " + esc(event.option) + " »" : "");
      });
    }
    return '<section class="sum-focus">' +
      '<div class="sum-head">' +
      '<span class="sum-idx">' + row.position + "</span>" +
      icon(icons.focus[row.id], row.name, 44) +
      '<span class="sum-title">' + esc(row.name) + "</span>" +
      (row.days !== daysPerFocus ? '<span class="sum-term">' + row.days + " j</span>" : "") +
      '<span class="sum-date">' + esc(date(row.completes_on)) + "</span></div>" +
      section("🔬", "Technologies", (row.technologies || []).map(function (tech) {
        return item(icons.tech[tech.id], tech.name, designer(tech.designer));
      })) +
      section("🎖️", "État-major", (row.staff || []).map(function (member) {
        return item(icons.staff[member.id], member.name, esc(member.post));
      })) +
      section("🛠️", "Conceptions", (row.designs || []).map(function (design) {
        var parts = design.modules.slice();
        if (design.engine_level) parts.push("moteur +" + design.engine_level);
        if (design.armor_level) parts.push("blindage +" + design.armor_level);
        return item(icons.chassis[design.chassis_id], design.name,
          esc(design.chassis + (parts.length ? " : " + parts.join(", ") : "") + " · coût " + design.cost));
      })) +
      section("🔧", "Production", (row.production || []).map(production)) +
      section("🏗️", "Construction", (row.construction || []).map(construction)) +
      section("📜", "Doctrines", (row.doctrines || []).map(function (doctrine) {
        return item(icons.doctrine[doctrine.id], doctrine.name,
          esc(doctrine.folder + (doctrine.track ? " › " + doctrine.track : "")));
      })) +
      section("📰", "Événements", ofKind("event")) +
      section("📋", "Décisions", ofKind("decision")) +
      section("💬", "Commentaires", (row.comments || []).map(function (text) {
        return '<p class="sum-note">' + esc(text) + "</p>";
      })) +
      "</section>";
  }

  function draw(file) {
    icons = icons || readIcons();
    // A line building a design of the plan shows its chassis.
    Object.keys(file.focus_designs || {}).forEach(function (focusId) {
      file.focus_designs[focusId].forEach(function (design) {
        var src = icons.chassis[design.chassis];
        if (src) icons.item["design:" + design.design] = src;
      });
    });
    var rows = file.focuses || [];
    var last = rows.length ? rows[rows.length - 1].completes_on : null;
    var name = (file.name || "").trim() || "Plan";
    body.innerHTML = '<header class="sum-plan"><h2>' + esc(name) + "</h2>" +
      "<span>début " + esc(date(file.start_date || "1936-01-01")) + " · " + rows.length +
      " focus" + (last ? " · fin " + esc(date(last)) : "") + "</span></header>" +
      rows.map(function (row) { return focusBlock(row, file.days_per_focus); }).join("");
  }

  function done(ok) {
    status.textContent = ok ? "Copié." :
      "Copie refusée par le navigateur : sélectionnez le résumé et copiez-le.";
    status.className = "status " + (ok ? "ok" : "bad");
  }

  /* Copied as HTML, icons included, with its text beside it for where HTML cannot go. The
     clipboard API wants a secure context: elsewhere, the older command copies a selection. */
  function copy() {
    function fallback() {
      var range = document.createRange();
      range.selectNodeContents(body);
      var selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      var ok = false;
      try { ok = document.execCommand("copy"); } catch (error) { ok = false; }
      selection.removeAllRanges();
      done(ok);
    }
    if (window.ClipboardItem && navigator.clipboard && navigator.clipboard.write &&
        window.isSecureContext) {
      navigator.clipboard.write([new ClipboardItem({
        "text/html": new Blob([body.innerHTML], { type: "text/html" }),
        "text/plain": new Blob([body.innerText], { type: "text/plain" })
      })]).then(function () { done(true); }, fallback);
    } else {
      fallback();
    }
  }

  document.querySelector("#copy-summary").addEventListener("click", copy);

  return {
    /* Draws an exported plan file and opens the dialog on its top. */
    show: function (file) {
      draw(file);
      status.textContent = "";
      dialog.showModal();
      body.scrollTop = 0;
    }
  };
};
