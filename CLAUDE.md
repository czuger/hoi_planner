# CLAUDE.md

Guidance for Claude Code (claude.ai/code) working in this repository.

## What this is

A planner for the **German national focus tree** of Hearts of Iron IV, and the research to go with it. The catalogs are parsed out of saved copies of wiki pages into JSON files that the binary compiles in; a local SQLite database holds the plans. The web UI is one screen (`/`). On the left, the focus catalog, with its search and filters. On the right, the plan: one line per focus, in seven aligned columns. The first is the focus itself, dragged into order and showing the date it completes. The second holds only a 🔬 when the focus researches technologies (each taking the date of its focus), which opens the **research screen** at its date: the tree of each research area, drawn after the game's. The third holds only a 🎖️ when the focus hires staff of the *German Reich* page (the designers excepted, which belong to technologies), each taking its date and filling the post of its table (Heinz Guderian → Theorists, Krupp → Industrial concerns), which opens the **recruitment screen** at its date: who holds each post then, and the candidates, in four tabs, drawn after the game's. The fourth holds only a 🔧 when the focus changes production (a line started, changed or stopped), which opens the **production screen** at its date: the lines running then, in four tabs, drawn after the game's. The fifth holds only a 📜 when the focus picks doctrines, which opens the **doctrine screen** at its date: each folder's grand doctrines and tracks, the one holding each slot lit. The sixth holds only a 📰 when events or decisions are meant to come from the focus, which opens the **event screen** at its date: an event planned there with its options as buttons, the one meant to be taken lit. The seventh holds free comments, written on the line itself. Every screen is a `<dialog class="screen">` with the same frame: ◀ ▶ stepping through the plan (which selects the line it shows), tabs counting what this focus does in each, a search box fading what does not match and marking the tabs that hold some. Clicking a focus in the catalog adds it and selects its line, and clicking a line selects it: the selection is only a highlight. `/technologies` and `/staff`, the pages this used to be split over, redirect to `/`. Plans are saved in the database under a name.

The catalog only offers what the plan can actually take next: the wiki's "Requires …" lists are parsed too, so a focus stays out of the list until its prerequisites are in the plan.

**No icon is ever downloaded and nothing here touches the network.** `data/focuses.html` and `data/technologies/*.html` are wiki pages saved by hand, and a focus or a technology keeps a *link* to the wiki's copy of its icon: the browser is what fetches the images.

**Where the pages come from.** The saved pages are copied from a local scraper's mirror of the wiki, `~/python/perso/scraper/pages/hoi4.paradoxwikis.com/`, one file per page under its wiki title: `German_national_focus_tree.html` → `data/focuses.html`, `German_Reich.html` → `data/politics.html`, `<Name>_technology.html` → `data/technologies/` (the DLC versions, not the `(Basic)` ones), `Land_doctrine.html`, `Naval_Doctrine.html`, `Air_Doctrine.html` → `data/doctrines/` (not the `~hash` duplicates, nor `Doctrine(s).html`, which is the officer corps page), `German_decisions.html`, `German_events.html`, `German_events_WtT.html`, `German_events_MtG.html`, `German_events_GD.html`, `SS_recruitment_events.html` → `data/events/` (not `German_events_2.html`, a redirect copy of WtT). Copying is done by hand and nothing reads the mirror directly. The focus and politics copies in `data/` are older saves than the mirror's, so after copying a newer page in, re-run the matching `parse-*` command and read `git diff data/` before trusting the parser with it.

## Commands

```sh
cargo run                                   # serve on http://127.0.0.1:5000, logs at info
cargo run -- parse-focuses                  # data/focuses.html -> data/focuses.json
cargo run -- parse-technologies             # data/technologies/*.html + politics.html -> technologies.json + equipment.json
cargo run -- parse-politics                 # data/politics.html -> politics.json + staff.json
cargo run -- parse-doctrines                # data/doctrines/*.html -> doctrines.json
cargo run -- parse-events                   # data/events/*.html -> events.json (reads focuses.json)
cargo run -- healthcheck                    # ask a running server for /health, print the answer
cargo test                                  # unit tests + tests/ (SQLite in a temporary folder)
cargo test --test planner_api <name>        # one integration test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

No external service is needed: the database is one SQLite file, `data/plans.db` (sqlx, with SQLite bundled and built from C sources, so a build needs a C compiler), created with its folder when the app opens it, its schema in `migrations/` (applied at startup by `sqlx::migrate!`, compiled into the binary). It holds the plans and nothing else: the catalogs are `data/focuses.json`, `data/technologies.json`, `data/staff.json`, `data/equipment.json`, `data/doctrines.json` and `data/events.json`, compiled into the binary (`service::bundled_catalogs`), read once at startup into `AppState::catalogs`, and never seeded. A re-parsed page reaches the app with the next build. Nothing is configured from the environment: the address, the log level and the data folder are fixed, except the socket and data folder `cargo deploy` hands over (`HOI4_PLANNER_SOCKET`, `HOI4_PLANNER_DATA_DIR`), the only variables the app reads.

## The rules of a plan

A national focus costs **35 days** unless it is one of the few that take half a term (**14**) or two (**70**), so a plan is an *order* plus the handful of focuses that differ: each completes when everything before it is done plus its own term, and the start date itself is not counted as a day of work. From the default 1 Jan 1936, an unmarked first focus lands on 5 Feb 1936.

The wiki page carries no duration to parse, so the odd term is picked by hand on the focus's row in the plan (a `14 / 35 / 70` picker, the middle button being the plan's own `days_per_focus` and clearing the mark) and kept in `focus_days`, `{focus id: days}` holding **only** the focuses that differ. Keyed by id rather than by position, so dragging cannot move a term onto the wrong focus; a mark for a focus not in the order is dropped on save (`PlanRecord::store`), and one that is not positive falls back to the default rather than failing (`domain::days_for`).

Nothing derived is stored: `focus_ids`, `focus_days`, `focus_technologies`, `focus_staff`, `focus_production`, `focus_doctrines`, `focus_events`, `event_options`, `focus_comments`, `technology_designers`, `start_date` and `days_per_focus` are the plan, and `domain::schedule` makes the dates.

The plan being built is kept too, without being named: every edit is written to **the draft**, one row of `plans` under an id no name can slug to (`domain::DRAFT_PLAN_ID`, `~draft`), so closing the tab loses nothing and the page comes down with it already in hand. It is left out of `PlanRecord::list_saved`, as it belongs to the panel and not to the dropdown, and **Vider** is what throws it away (`DELETE /api/draft`), leaving the saved plans alone.

## What a focus depends on

The page states a focus's prerequisites in the second cell of its row, in two forms and no others (there is no "all of the following"):

- **`Requires the following:`**: every focus in the list must be taken.
- **`Requires one of the following:`**: any one of them will do, and this form can be nested inside the first ("requires A, and one of B or C").

Both are stored as the same shape, `requires`: **a list of groups of focus ids, each group needing one of its focuses taken**. "The following" is one group per focus, "one of the following" is a single group of them all, and a nested list is just another group, which makes checking a plan one test rather than two (`Focus::unmet`). A row's `Mutually exclusive with:` becomes `excludes`, made symmetric at parse time because the page does not always write both sides.

Both are parsed by walking the tags (`wiki::requirement_list`) rather than with a regex: the lists nest, and no regex can tell which `</ul>` closes which. What the catalog cannot name (an ideology, a country, a focus from a branch this saved page does not carry) is dropped once the whole page is read, and a group that empties out stops being a requirement at all rather than stranding its focus forever.

A focus is **available** when every group is met and nothing it excludes is planned. That is what the catalog filters on (« seulement les disponibles », on by default; turn it off and a gated focus is dimmed, locked, and still clickable), and what `schedule` re-checks *in order*: a prerequisite has to come **earlier**, so dragging one below what needs it marks that row `needs`/`clashes` rather than quietly dating a plan nobody could play.

## Technologies

The research tree is country-agnostic: the pages describe what every nation shares, and nothing here filters it for Germany. `data/technologies/` holds the DLC version of each page (the `(Basic)` pages are not used), and `wiki::parse_technology_pages` reads them together, as prerequisites cross pages. A section whose notice says "Available only with the … DLC disabled" is skipped, so **every DLC is taken to be on**. The secret and special-project techs are kept: they have no year and no research time, and the research screen hides them behind a checkbox, unless one is planned.

A Prerequisites cell is `–`, links (each one a group), `One of:` and a list (one group), and links after a red `Excludes` (exclusions, made symmetric). "Can unlock this tech" and "Starts with this tech" cells are **not** prerequisites: their links go to other countries' focuses, some with the very anchor of a technology. A link is only followed within a page or to a `*_technology` page, and matched case-insensitively, as the wiki is inconsistent. What the catalog cannot name is dropped, as for focuses. Two links are dead on the saved pages: `#Engine_IV` (Centrifugal Jet) and `#Amphibious_Light_Tank_Chassis` (Amphibious Drive), so those two technologies come out with no prerequisite.

**For now a technology has no research schedule of its own.** A plan keeps `focus_technologies`, `{focus id: [technology ids]}`, and a technology completes when its focus does; one focus can carry several. `base_days` is parsed and shown, but drives no date. Keyed by focus id, so dragging a focus carries its technologies along. Removing a focus removes them too (`drop()` in `app.js` says how many, and `PlanRecord::store` trims the same way), as a technology has no date without its focus. The staff are attached the same way (see below).

A technology is **available** on a line when every group is met by what is on that line or an earlier one, and nothing it excludes is planned anywhere; a planned one that is not warns (`⚠`). **What Germany has from the beginning is the plan's base** (« de base »). The research pages do not say it, but the *German Reich* page does: its *Research* section has one tab per start date (1936, 1939), each a table of what the country starts with, which `wiki::parse_starting_research` reads (a list « without » a DLC is skipped, every DLC being on; the doctrine table below is not research). The page lists only the latest of a line, so `wiki::mark_starting` adds everything they need (a « one of » group nothing meets is left alone, as the page does not say which), and it still uses the game's older names: a name is matched ignoring case, spaces and punctuation (« Inter-War Armored Car »), then with a hull's generation turned into its year (« Basic Destroyer » → « 1936 Destroyer », early/basic/improved/advanced → 1922/1936/1940/1944), then as the start of a single name (« Improved Light Tank » → « … Chassis », « Panzerschiff » → « panzerschiffe »). `parse-technologies` reads the country page for this, writes the years in `starting` (left out of the JSON when empty), fails if the page lists no starting research, and prints the names nothing matched (« Midget Submarine », in 1939). On the page, the base is the start date the plan begins from: the latest not after its start date, or the earliest (`baseYear` in `static/technologies.js`). It meets any prerequisite without being planned; planning one by hand warns (« déjà acquise de base »), and the research screen will not plan one.

**The plan's column shows only a 🔬**, lit on a focus that researches something (its tooltip lists what, with the designers, and it turns red if one warns), faint on the others until the line is hovered: clicking it opens **the research screen** at that focus (`static/technology_screen.js`, a `<dialog id="tech-screen">` in the template, ◀ ▶ stepping through the plan, the catalog handed over in its hidden `#tech-list`). One tab per research area (the page it comes from), the tab of the focus's first technology first; each draws the area's tree after the game's: its branches (the page's sections) side by side, its years down the side (the undated ones last), each technology a box joined by a curve to what it needs in the area (dashed for « one of », green once met), hovering one lighting up what it needs and what it opens. A box says where it stands at that date: in the base (dark green, « de base », not clickable), researched (green, planned on an earlier line, « ligne n »), researched here (gold), planned later (dashed, with its line and date), available, or locked (🔒, its title saying why). Clicking it researches it on the screen's focus, moving it there from any other line, or takes it back if it is already there. A search box fades the boxes that do not match and marks the tabs that hold some; each tab counts what this focus researches in it.

These rules live **only** in `static/technologies.js`: the server answers nothing about the order of technologies, so they are not part of the duplication below.

## Staff and designers

The staff catalog is the *Staff and designers* section of `data/politics.html`, its **Personnel** and **Companies** tables (advisors, theorists, chiefs, high command, field marshals, generals, admirals, industrial concerns, designers) and not the Organizations, which are the designers' trait trees. `wiki::parse_staff` reads it into `StaffMember`s, and `parse-politics` writes them to `staff.json`.

**The designers are not staff.** They stay in `staff.json`, but the page splits them out (`StaffMember::is_designer`: the tables ending in "designers", not the industrial concerns): the recruitment screen never shows them, and `planner.html` hands them over in a hidden `#designer-list`, which `Planner.designerPicker` reads for the technologies and the production lines. What follows about the staff is about everyone else.

**A member's post is the table it is listed in** (`section`). Someone listed in several tables is one member per table, with the table in the id (`Heinz_Guderian__Theorists`, `Heinz_Guderian__Generals`), so picking the row is choosing the post. Like a technology, a member is hired **with a focus** and takes its date: a plan keeps `focus_staff`, `{focus id: [staff ids]}`, and removing a focus removes its staff (`drop()` in `app.js`, `PlanRecord::store`). A member is hired once, on one line. Slots are not counted: the page does not say how many each post holds.

A member's requirements are focus ids, **not resolved against the catalog**: about half run through branches the saved focus page does not carry, and those are named from their id. On a line, a member is hirable when every group is met by a focus on that line or an earlier one, and nothing it excludes is planned; otherwise it warns (`⚠`) but can still be hired. Like the technology rules, these live **only** in `static/staff.js`.

**The plan's column shows only a 🎖️**, lit on a focus that hires someone (its tooltip lists who, with their post, and it turns red if one warns), faint on the others until the line is hovered: clicking it opens **the recruitment screen** at that focus (`static/staff_screen.js`, a `<dialog id="staff-screen">` in the template, ◀ ▶ stepping through the plan, the members handed over in its hidden `#staff-list`). Four tabs, grouping the page's tables (`POSTS` there; a table it does not name lands in the high command): **Gouvernement** (Political Advisors), **Haut commandement** (Theorists, the three chiefs, Military High Command), **Commandants** (Field Marshals, Generals, Admirals), **Industrie** (Industrial concerns). Each post is a framed row of who holds it at that date, hired on this line (gold, « recruté ici ») or an earlier one (green, « ligne n »), or « poste vacant », above the others' portraits: hired later (dashed, with its line and date), available, or locked (🔒, its title saying why, and « dès le … » when a later line of the plan meets its requirements: the latest group's earliest focus). A member with no portrait on the page shows its initials. Clicking a portrait hires it on the screen's focus, moving it there from any other line, or lets it go if it is already there. A search box fades the portraits that do not match and marks the tabs that hold some, « seulement les disponibles » (off by default) hides the locked ones, and each tab counts who this focus hires in it.

**A technology can be tagged with the designer it is meant for**, which is all a designer does here. It is a note of intent and dates nothing: a plan keeps `technology_designers`, `{technology id: staff id}`, keyed by technology as one is planned once, so moving it carries the tag along. On the research screen, a box researched at the screen's focus has a « + concepteur » that opens a list of every designer, grouped by table, the area's own table first (Tank designers for Blindés, Aircraft for Aviation, Ship for Marine and Soutien naval, Materiel otherwise), and a tagged box shows the designer, its logo first. A designer has requirements like any member (four do: the Czech ones need *Integrate Czech Manufacturers*); when the technology's line, or an earlier one, does not meet them, or the plan takes a focus that excludes the designer, the box and the 🔬 warn (`⚠`) and the list marks it « 🔒 », still pickable. A tag goes with its technology: pruned on the page at every redraw (`static/technologies.js`), and again by `PlanRecord::store`. A plan from before this may hire designers on its lines: `app.js` drops them from `focus_staff` when the plan is loaded (`ctx.designers.has`), keeping their tags, and the file's echo leaves them out of the staff.

## Production

**The items come from the research pages**, not a page of their own: in each technology's Effects cell, the *Enables* block draws what it unlocks as boxes (`eu4box-inline` divs on land and in the air, `innercollapse` tables at sea), and `wiki::equipment_box` keeps those that are something a factory builds. A box is kept when it takes resources (a link to `/Production#Resources`) and costs a plain number, which units and tactics do not, and is not a module: on land and in the air a module writes a signed value (`+6`, `-35%`) for what it changes, and at sea only a hull states a `Service manpower`. The artillery page alone draws its boxes in an *Equipment* section of their own, below the tables, and its rows link down to them (`#Towed_Artillery_(Equipment)`): `listed_boxes` collects the boxes outside any table by their anchor, and `linked_boxes` follows an Effects cell's links to them, falling back on the link's text, as the page misspells two anchors (`Advaced_Artillery_(Equipment)`, `Advaced_Anti-Tank_(Equipment)`). With every DLC on, tanks, planes and ships are designed in game, so what comes out for them is the chassis, airframe or hull, priced without modules. An item belongs to the first technology showing it, its id is its name underscored, and `naval` says dockyards build it. `parse-technologies` writes them to `equipment.json` (`parse_equipment_pages` walks the same tables as `parse_technology_pages`, skipping the same DLC-off sections), and refuses to write either file if either comes out empty.

**A plan keeps snapshots of its production lines**, `focus_production`, `{focus id: [{line, equipment, factories, designer}]}`: on each focus that changes a line, the line as it stands from that date. `line` is the line's id in the plan (`l1`, `l2`, …), shared by its snapshots; walking down the plan, the first snapshot of a line starts it, each later one replaces it, and one with no factory stops it (factories from 0 to `rules::MAX_LINE_FACTORIES`, the designer optional, a staff id). What runs at a focus is that walk, made twice, like the schedule: in `static/production.js` (`running`), which draws the screen, and in `domain::production_changes`, which the file's echo and the text are written from. Change the rule in one and change it in the other. Snapshots rather than differences, so a focus dragged elsewhere still holds a whole line: one dragged above a line's start becomes its start. A plan from before lines could change has no `line`: each of its entries is a line of its own, numbered by `domain::assign_line_ids` (in key order, skipping ids in use) when a body is read (`PlanFields::from_json`) and when a row is (`PlanRecord`), and by `load` on the page. **Nothing is computed from a line** (no output, no efficiency), only the factories and dockyards it takes; the footer totals those running at the end of the plan. Removing a focus removes its snapshots (`drop()` in `app.js`, `PlanRecord::store`).

**The plan's column shows only a 🔧**, lit on a focus that has snapshots (its tooltip says what they change, and it turns red if one warns), faint on the others until the line is hovered: clicking it opens **the production screen** at that focus (`static/production_screen.js`, a `<dialog id="prod-screen">` in the template, ◀ ▶ stepping through the plan). Four tabs, after the game: **Équipement** (Infanterie, Artillerie, Compagnies de soutien, and lost items), **Blindés**, **Aviation**, **Marine**, each with the factories running in it. One card per line running at that date, laid out after the game's (two side by side when the screen is wide): a bar with the item's name, the designer (« + concepteur » opens the designers' list, the tab's table first) and the factories (− / + , Shift for 5, or typed), then the item's picture with its research area and cost (clicking it switches the line to another item), the ×10 / ×5 / ×1 buttons and a fixed grid of slots, five a row, three rows of military factories (green) or two of dockyards (blue), inline SVG symbols in the dialog. Each slot stands for the line's ×1, ×5 or ×10, the last used one filled in proportion and what the grid cannot hold written « +n » in its corner; the scale picked is kept per line until the page reloads, and otherwise the smallest one fitting the grid is used. The bar also says what this focus changes on the line (« nouvelle », « 10 → 15 », « concepteur »). A line started here is removed with ✕ (every snapshot of it); one started earlier is stopped with ⏹, and ↺ takes back this focus's change. Lines stopped here are listed greyed under the cards. Every edit writes the whole line on the screen's focus (`set`); an edit that leaves it as it was before drops the snapshot, and what it changes is carried down to later snapshots still holding the old value, so a later change of factories does not undo an item switched here.

**« + Ajouter une production »** opens the item list beside the cards (`#prod-list`, drawn in the dialog, the tab's research areas only). An item is available at a focus when its technology is researched by then: planned on that line or an earlier one, or in the plan's base (`researchedThrough` of the technology pane). Otherwise its row is locked (🔒) and hidden under « seulement les disponibles » (on by default), and a line of it warns (`⚠`), as does one whose designer the line cannot have yet.

## Doctrines

**The doctrines come from the land, naval and air doctrine pages** (`wiki::parse_doctrine_pages`): each is an `<h4>` in a table cell, under *Grand Doctrines* or, for a subdoctrine, under its track's `<h3>` in *Subdoctrines*. The folder is the page (`Terre`, `Mer`, `Air`), the id the headline's anchor (the folder in front if an earlier page used it), the icon the cell's first `/File:` link (a DLC notice above it carries a picture of its own), the effects the cell's list, a subdoctrine's milestones the headings of the row above its own. « Available only with: Communism » is kept apart as `restricted_to`; the DLC notices are not kept, every DLC being on. The *Starting Doctrines* table's `Countries` column (not the 1939 one) flags Germany's: Mobile Warfare, Trade Interdiction, Battlefield Support. Doctrines cost experience, not time, so nothing dates them.

A plan keeps `focus_doctrines`, `{focus id: [doctrine ids]}`; a doctrine is planned once. A folder holds one grand doctrine at a time and each track one subdoctrine: that is the doctrine's **slot**. Picking another for a held slot is a **switch**, which the game allows: the pick says « remplace X » (the starting doctrines hold their slots from the start), and only two for one slot on the same line warn (`⚠`). These rules live **only** in `static/doctrines.js`.

**The plan's column shows only a 📜**, lit on a focus that picks doctrines (its tooltip lists them, with what each replaces, and it turns red if one warns): clicking it opens **the doctrine screen** at that focus (`static/doctrine_screen.js`, `<dialog id="doct-screen">`, the doctrines handed over in its hidden `#doct-list`). One tab per folder; each draws its grand doctrines in a framed row, then its tracks side by side, each headed by the doctrine holding it once the focus is done (or « vacant »). A doctrine says where it stands then: held from the start (« au départ », not clickable), held from an earlier line (« en place · ligne n »), picked here (gold, « remplace X »), picked on an earlier line and replaced since (« remplacée »), picked later (dashed), or free to pick. Clicking one picks it on the screen's focus, moving it there from any other line, or takes it back if it is already there; the tooltip has its effects and milestones.

## Events and decisions

**The German event and decision pages** (`wiki::parse_event_pages`): each entry is an `eu4box` with an `<h3>` title, its id the game's (the `<abbr>` title: `germany.4`, `GER_reichskommissariat_norwegen`), the headline's anchor otherwise. An event keeps its options (`option_title`) and is listed under its page's label; a decision keeps its cost in political power and is listed under the page's `<h2>` category. `kind` tells them apart; both are in `events.json`.

**What an entry needs is focuses, resolved against `data/focuses.json`** (so `parse-events` reads it, and `parse-focuses` comes first). An event needs what fires it: its *Is triggered only by* items are alternatives, a focus link, or an event whose own needs are followed (a loop stops there), or anything else, which lifts the whole choice. A decision needs the focuses its *Visibility requirements*, *Prerequisites* and *Activation requirements* items name, by link (`Condition`) or as text (« Has completed the focus A or B », matched by name). A group naming a focus the catalog does not carry is dropped whole, as that focus might be what meets it.

A plan keeps `focus_events`, `{focus id: [ids]}`, and `event_options`, `{event id: option}`, the place from 0 of the option an event is meant to take, keyed by event as one is planned once, pruned with it (on the page at every redraw, and by `PlanRecord::store`). On a line, an entry is available when every group is met by that line or an earlier one; otherwise it warns (`⚠`) but can still be planned. These rules live **only** in `static/events.js`.

**The plan's column shows only a 📰**, lit on a focus that plans events or decisions (its tooltip lists them, with the option chosen, and it turns red if one warns): clicking it opens **the event screen** at that focus (`static/event_screen.js`, `<dialog id="event-screen">`, the entries handed over in its hidden `#event-list`). Two tabs, **Événements** and **Décisions**, each grouped by page or category. An entry says where it stands then: planned on an earlier line (« ligne n », with the option chosen), here (gold), later (dashed), available (a decision's cost), or locked (🔒, its title saying why, and « dès le … » when a later line meets it: the latest group's earliest focus); « seulement les disponibles » (off by default) hides the locked ones. Clicking one plans it on the screen's focus, moving it there from any other line, or takes it back. An event planned here lists its options as buttons, as the game does: clicking one chooses it, clicking it again forgets it.

## Comments

Free text, with no catalog and no rule: a plan keeps `focus_comments`, `{focus id: [text]}`, drawn as chips in the last column of the focus's line, the only one that still holds chips. The cell's « + » writes one, a double click rewrites it (Enter keeps it, Shift+Enter is a new line, Escape gives up, leaving the box keeps it), and emptying it removes it. Comments drag within and between lines, and go with their focus when it is removed (`drop()` in `app.js`, `PlanRecord::store`). On the page each comment gets an id of its own (`state.comments` holds ids, `state.commentText` their texts), as two comments can say the same thing and `detach`/`dragChips` move chips by id; those ids are never stored. All of it lives in `static/comments.js`.

## Architecture

Stack: axum (HTTP), askama (server-rendered HTML in `templates/`), sqlx on SQLite. No front-end build: `static/app.css`, `static/favicon.svg` (the tab icon, a gold star on green, an SVG so it compiles in as text like the rest), `static/common.js` (what the scripts share: requests, the draft timer, the two rules, `detach`, taking an id out of a `{focus id: [ids]}` map, `dragChips`, the comments' dragging, and `designerPicker`, the designers' list a research box and a production line pick from), `static/app.js` (the plan's state, the focus catalog, the lines and their focus column, saving and files), then one pair per column, each called once by `app.js` with a `ctx` giving it the shared state, the selection, the dates, the focus names and the designers: `static/staff.js` (`Planner.staffPane`: the staff column and the rules of a hire) and `static/staff_screen.js` (`Planner.staffScreen`, the screen it opens), `static/technologies.js` (`Planner.technologyPane`: the research column and the rules of a technology, handed to production as `ctx.technologies`) and `static/technology_screen.js` (`Planner.technologyScreen`, the screen it opens), `static/production.js` (`Planner.productionPane`: the production column and the walk down the plan, with the technology pane in its `ctx`) and `static/production_screen.js` (`Planner.productionScreen`, the screen it opens), `static/doctrines.js` (`Planner.doctrinePane`: the doctrine column and the walk of the slots) and `static/doctrine_screen.js` (`Planner.doctrineScreen`), `static/events.js` (`Planner.eventPane`: the event column, the rules of an entry and its option) and `static/event_screen.js` (`Planner.eventScreen`), and `static/comments.js` (`Planner.commentPane`: a column and no tab, with `load`/`stored` turning the plan's texts into the page's ids and back). One binary (`src/main.rs`), whose subcommands are in `src/cli/`.

Layers, from the inside out:

- **`src/domain/`**: pure, no I/O, unit-tested. `Focus` (`unmet`, `conflicts`, `available`), `Catalog` (focuses by id), `schedule` (`schedule`, `days_for`, `completion_date`, `total_days`, `parse_start`, `ScheduleRow`), `Plan` and `DRAFT_PLAN_ID`, `PlanFields` (what a plan is made of, and the one check of a posted body: a save, the draft, an export and an imported file all go through `PlanFields::from_json`), `plan_file` (the exchange format: `PlanFile`, `read_plan_file`), `plan_echo` (the file's readable echo: `EchoRow` and the items it names), `plan_text` (a plan as text to copy, from a `PlanFile`'s echo), `slugify`, `rules` (the constants of the game), `Technology` and `TechnologyCatalog` (technologies by id), `StaffMember` and `StaffCatalog` (staff by id), `Equipment` and `EquipmentCatalog` (items by id), `ProductionLine` and `ProductionChange` (`production_changes`, `assign_line_ids`), and `Catalogs`, the four together. Each catalog keeps its entries in page order (`entries()`), sorted by `position`, which is the order the page draws them in.
- **`src/wiki/`**: pure too, the saved pages to catalogs. `html_token` is a tolerant tokenizer, on which `requirement_list` (the `<ul>`/`<li>` nesting of one cell) and `html_tree` (a whole tree, as the country page's tables nest and span rows) are built. `focus_page::parse_wiki_page` reads the focus page. `leaders_page::parse_leaders` and `staff_page::parse_staff` read the *German Reich* page (`data/politics.html`) into `PoliticsEntry`, a focus's shape with `section` being the leader's ideology or the staff's table: advisors, theorists, chiefs, high command, commanders, concerns, designers, but not the organizations, which are the designers' trait trees. A leader's "Via focus" routes are one group; a Requirements cell is a boolean tree (`Condition`: "One of"/"All of", "Has (not) completed focus", "Visible when" included) brought to groups, with whatever is not a focus dropped and an alternative left with no focus lifting the whole choice. These focus ids are **not** resolved against the catalog: most routes run through branches the saved focus page does not carry. `technology_page::parse_technology_pages` reads the research pages and `starting_research::parse_starting_research` the country page's starting research, which `starting_technologies::mark_starting` flags (see Technologies), and `parse_equipment_pages` what they unlock, through `equipment_box` (see Production). `doctrine_page::parse_doctrine_pages` reads the doctrine pages, `event_page::parse_event_pages` the event and decision pages (see those sections).
- **`src/db/`**: the plans only, one row each in the STRICT `plans` table, under an integer `id` and keyed by `slug` (the plan's id, the draft's `~draft` included). `Store` holds the database (`Store::open`, `ping`, which is what `/health` asks, and `close`, after which every call fails as a database error). SQLite has a single writer, so `Store` holds two pools: writes go through one of a single connection, reads through a `read_only` one. Both are built from `SqliteConnectOptions`, never a URL: WAL, `synchronous` NORMAL, `foreign_keys` ON, a 5 s busy timeout, and `create_if_missing` on the writer only. `PlanRecord` has async functions taking the store. `focus_ids` and the maps of a plan are `TEXT` columns of JSON, checked by `json_valid`, as they are only read whole and may hold ids the catalogs have lost. Saving is one upsert on `slug` that leaves `created_at` alone. Stamps are ISO 8601 UTC text to the microsecond, which sorts chronologically. Column types are limited to what STRICT allows (`INTEGER`, `REAL`, `TEXT`, `BLOB`, `ANY`), every column is `NOT NULL`, and a field added to a plan is a new migration adding a column with a default. sqlx takes only SQL known at compile time, which is why the column list is a macro (`columns!`) joined with `concat!`.
- **`src/service/`**: one use case per file. `save_plan` (slug + name checks), `draft`, `PlanDownload` (a plan as the file a browser saves), `parse_focuses`, `parse_technologies`, `parse_politics` (the saved pages to the JSON of `data/`), `bundled_catalogs` (that JSON as compiled into the binary, which is what the app serves). Services do not print; the CLI says what happened.
- **`src/web/`**: `router.rs` lists the routes. `main_handlers` serves the page (`PlannerPage` built from `PlannerData`, `templates/planner.html`, which draws the catalogs' rows (`FocusRow`, `TechnologyRow`, `StaffRow`, `EquipmentRow`, `DoctrineRow`, `EventRow`, one file each) with their `data-requires` / `data-excludes` and hands the draft over in `data-draft`; the lines are drawn and dated in the browser), the redirects of `/technologies` and `/staff`, and `/health`. `static_asset` serves `static/`, compiled into the binary (`include_str!`) with an `ETag` hashed at compile time; a file added to `static/` must be listed there, which a unit test checks. `plan_handlers` and `plan_file_handlers` speak JSON, as the planner is one screen that never reloads. Every API failure is an `ApiError`: `{"error": "..."}` and a status, 503 when the database failed, so that it reads as a message next to the save button. The page itself still draws when the database fails, catalogs included, saying so. Exporting the panel, its text and importing a file need no database, as they only read the catalogs.
- **`src/cli/`**: `Command` (the command line), `run`, `serve`, `healthcheck`, `listener` (TCP, or a Unix socket when `cargo deploy` sets `HOI4_PLANNER_SOCKET`: a stale one removed first, `0666`, removed at SIGTERM or Ctrl-C). Beside it, `src/config.rs` (`AppConfig`: the address, the socket and the database file) and `src/data_files.rs` (`DataFiles`: where the `parse-*` commands read the saved pages and write the catalogs).

**Every link is relative** (`static/app.js`, `api/plans`, the redirects' `./`): a proxy may serve the app under a sub-path it strips, and the app does not know which.

### One page, one plan

All the scripts edit one `state` (`app.js`), and every edit writes the whole plan to the draft. **Two tabs open at once still overwrite each other**: last write wins.

### The one deliberate duplication

What a focus allows, its term and its completion date are computed **both** in `src/domain/` and in `static/app.js`. (The production walk is duplicated too, for the screen's sake: see Production.) Dragging has to re-date the whole list on every pointer move, and a round trip per frame would make the drag feel dead. The server's copy stays the authority for anything it answers itself: the dates written into an exported file. Change the rule in one and change it in the other.

## A plan as a file

Export and import move one plan between databases (a laptop's and the server's, or two people's) as a single JSON file. The format is `domain::plan_file`'s and the browser writes none of it: **Exporter** posts the panel and saves what comes back, **Importer** posts what it read off disk and draws what comes back.

```
POST /api/plans/export        the panel, as a download
GET  /api/plans/<id>/export   a saved plan, same file, for curl
POST /api/plans/import        a file, checked, handed back as a plan to draw
POST /api/plans/export/text       the panel, as plain text to copy and paste
GET  /api/plans/<id>/export/text  a saved plan, same text
```

**Texte** shows the plan as plain text in a dialog with a **Copier** button: one numbered line per focus with its date and name (its term only when it differs from the plan's), then its technologies (each with its designer in brackets), staff, what it does to production (« 10 usines · Weapons I (Rheinmetall) » for a line started, « Weapons I → Weapons II : 5 → 10 usines, concepteur Rheinmetall » for one changed, « Weapons I arrêtée » for one stopped) and comments on indented lines. The server writes it (`domain::plan_text`) from the file's readable echo, so its dates are the server's like the file's; it is answered as `text/plain`, not as a download, and nothing reads it back. The `/` keeps these routes clear of any plan's id.

The file holds the plan and nothing else (`name`, `focus_ids`, `start_date`, `days_per_focus`, `focus_days`, `focus_technologies`, `focus_staff`, `focus_comments`, `technology_designers`, `focus_production`, `focus_doctrines`, `focus_events`, `event_options`) inside an envelope naming what it is (`format`, `version`), so a JSON file that is not one of ours is refused with a sentence instead of half-read into the panel. Beside them is `focuses`, a **readable echo**: each focus's name, term, completion date, technologies with their designers, staff with their posts, the production lines it starts, changes or stops (`change`: `new`, `changed`, `stopped`, with what changed: `name_before`, `factories_before`, `designer_changed`), doctrines with their folder and track, events and decisions with the chosen option's words, and comments, for whoever opens the file. An import ignores it, because the order is the plan and `schedule` makes those dates again. Nothing of the database travels: no id, no stamps, no timestamp of the export itself, and `focus_days` is sorted. Exporting one plan twice gives the same bytes, which is what lets a plan be diffed or kept in git. Version 2 added `focus_technologies`, version 3 `focus_staff`, version 4 `focus_comments`, version 5 `technology_designers`, version 6 `focus_production`, version 7 `focus_doctrines`, `focus_events` and `event_options`, version 8 the `line` of a production snapshot. Older files still import, version 1 (including those exported by the earlier Python version of this app) with no technologies, staff or comments, version 2 with no staff or comments, version 3 with no comments, version 4 with no designers, version 5 with no production, version 6 with no doctrines or events, version 7 with lines that only start (each numbered as a line of its own).

**Importing stores nothing.** A plan arriving is a plan being built, so it lands in the panel, where it is drawn, reordered, renamed and then saved like any other, and where the draft picks it up on the way. Ids this catalog does not have come back in `unknown`, `unknown_technologies`, `unknown_staff`, `unknown_equipment`, `unknown_doctrines` and `unknown_events` and stay in the plan rather than being dropped quietly; the panel says how many, and neither is drawn or dated.

`POST /api/plans/export` and `/import` share their path with a plan whose name slugs to `export` or `import`, which the router handles explicitly (`GET` and `DELETE` on those paths mean the plan).

## Deploying

With `cargo deploy`, described in `[package.metadata.deploy]` of `Cargo.toml`. Nothing about the server lives in this repository: its values come from the `DEPLOY_*` environment variables.

```sh
cargo deploy setup          # once: prepare the server
cargo deploy                # build, ship, restart, health check (/health)
cargo deploy rollback       # back to the previous version
cargo deploy status         # what runs, and what /health says
cargo deploy logs           # follow the service's journal
```

A release is the binary and nothing else, which is why `static/` and the catalogs' JSON are compiled in. The app gets its socket in `HOI4_PLANNER_SOCKET` and its data folder in `HOI4_PLANNER_DATA_DIR` (kept across releases; the database is its `plans.db` file, and what earlier versions left there, a `hoi4_planner.db` file or a `hoi4_planner.polodb` folder, is ignored), and runs sandboxed with no network: it opens no outgoing connection. A re-parsed page goes out with a deploy and nothing else: re-parsing is a laptop job, as the saved wiki pages are not shipped.

## Tests

Pure rules are unit-tested next to their code (`#[cfg(test)] mod tests`). `tests/` drives everything else, each file a topic: `focus_page`, `technology_page`, `politics_page`, `doctrine_page` and `event_page` (the parsers), `plan_storage` (the plans' records and services), `planner_api` and `plan_file_api` (the JSON routes), `planner_page` (the page, its assets, the old pages' redirects, `/health`), `import_commands` (the commands reading the saved pages). `TestApp::serving` runs the router on the catalogs a test hands it.

No test touches the network, and a database is a file in a temporary folder (`tests/common/temp_store.rs`, `TempStore`, removed with it), as the two pools cannot share an in-memory database. `tests/common/app.rs` holds `TestApp`, the real router on such a database, driven one request at a time; `TestApp::lose_database` closes the store, which is how every route is tested on a failing database.

The saved pages are never read by a test: `tests/common/wiki_markup.rs`, `technology_markup.rs`, `politics_markup.rs`, `doctrine_markup.rs` and `event_markup.rs` build the few rows of markup each test needs. To check the parsers against the real pages, re-run `parse-focuses`, `parse-technologies`, `parse-politics`, `parse-doctrines` and `parse-events`: `git diff data/` must be empty unless a parser was meant to change.

## Development guidelines

### Imports

- Prefer `crate::`-rooted paths for imports across modules; treat this as the Rust equivalent of "absolute imports."
- `super::` is acceptable within tightly nested module hierarchies (e.g. a tests submodule referencing its parent, or a submodule referencing its direct parent's types).
- Avoid deep `super::super::` chains — restructure the module tree instead.
- Avoid glob imports (`use foo::*;`) except for prelude modules explicitly designed for it, or in test modules (`use super::*;`).

### Type Annotations

- Annotate all `pub` function signatures explicitly (parameters and return type), even where inference would work.
- Let type inference handle local variable bindings inside function bodies.
- Prefer concrete types over generics unless genericity provides real, used value (called with more than one concrete type, or part of a public API meant to be generic).
- Avoid `Box<dyn Any>` and other type-erasure patterns unless strictly necessary; justify with a short comment.
- Avoid `Box<dyn Error>` for library code — prefer a concrete, well-typed error enum. `Box<dyn Error>` is acceptable at binary/application boundaries (e.g. `main`).

### Docstrings

- All `pub` items (functions, methods, structs, enums, traits) require a rustdoc comment (`///`), following standard rustdoc sections (`# Arguments`, `# Returns`, `# Errors`, `# Panics` as applicable).
- Private (non-`pub`) functions get a docstring only when the logic isn't obvious from the signature and name.
- Keep docstrings proportionate: short for simple functions, more detailed only when it adds real clarity.
- Do not restate information already conveyed by the signature (parameter types, obvious return values).
- Enforce at the crate level with `#![warn(missing_docs)]` (or `#![deny(missing_docs)]` for libraries).

### Comments

- Do not add comments to explain straightforward or self-evident code.
- Add comments only when the logic is genuinely complex, non-obvious, or could be misread.
- Keep comments short and synthetic — a brief note on intent or reasoning, not a narration of what the code does.
- Avoid verbose or redundant comments; never caption the obvious.

### Error Handling

- Use `Result<T, E>` for recoverable errors and `Option<T>` for absence. Do not use panics as control flow.
- Propagate errors with `?` rather than manual `match`/`if let` chains, unless the error needs to be transformed or contextualized at that point.
- Do not use `unwrap()` or `expect()` in library or production code paths. Reserve for tests, examples, and prototypes.
- If used outside those contexts because a failure is provably impossible, justify with a short comment (e.g. `// safe: regex is a compile-time constant`).
- Define proper error types (plain enums, or via `thiserror`) rather than stringly-typed errors (`Err("something failed".to_string())`) or blanket `Box<dyn Error>` in library code.
- Do not silently discard errors with `.ok()`, `let _ =`, or similar — handle, log, or propagate explicitly.
- `panic!` (and `unreachable!`, `todo!`, `unimplemented!` left in shipped code) is reserved for genuine invariant violations (bugs), not expected failure modes.

### Function Size & Decomposition

- Soft limit of 50 lines per function.
- If a function exceeds this limit, break it into smaller, well-named sub-functions, each with a single clear responsibility and its own concise docstring.
- Prefer composition of small functions over deeply nested logic or long procedural blocks.
- Prefer early returns / `?`-based flattening over deeply nested `match`/`if let` pyramids.

### Types & Modules

- One primary public type (struct, enum, or trait) per file, with its associated `impl` block(s).
- File name (snake_case) matches the type name (e.g. `struct UserAccount` → `user_account.rs`).
- Exceptions: small, tightly-coupled types may share the file with the primary type — e.g. an error enum returned by its methods, a config/builder struct feeding it, or a result type it produces.
- A closely-related family of small types with no independent identity (e.g. AST node variants, a state-machine's states) may live together in one file organized around the concept they jointly express, rather than one type per file. Split it out once it grows large enough to be its own topic.
- Traits implemented by multiple unrelated types get their own file; a trait implemented by only one type may be co-located with that type.

### File & Module Organization

- Avoid monolithic files. Split code by topic/responsibility into modules (`mod foo;`).
- Group related modules into a directory-based module tree (subpackages) when a topic grows large enough.
- Keep `mod.rs` / inline module-declaration files thin — `pub use` re-exports only, no implementation logic.
- Keep `lib.rs` / `main.rs` as a thin entry point: module declarations, top-level wiring, and re-exports — no business logic.

### General Principles

- Favor readability and small, testable units over cleverness.
- Prefer explicit over implicit in naming, typing, and structure.
- Split files as soon as they start doing "too much" rather than waiting for a refactor pass.
- Prefer composition over inheritance-like patterns; use traits for shared behavior, not deep hierarchies.
- Align with idiomatic Rust and clippy/rustfmt defaults rather than fighting them; deviate only when this style guide explicitly says so.

### Language

- Code is English, whatever language the prompt is in. Identifiers, function names, comments, docstrings, commit messages and log lines are written in English even when the request or the discussion is in French.
- User-facing text is French, and stays French. Error messages surfaced to users, CLI output, labels, templates — anything a reader sees is French, UTF-8, accents kept. Do not translate it, and write new user-facing text in French.
