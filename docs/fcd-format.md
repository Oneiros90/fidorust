# The FidoCAD `.fcd` format (FidoRust)

This guide explains how a FidoCAD drawing is stored as text, and how FidoRust stores layer names, colours, visibility, and project settings in the same file.

You do not need to edit these files by hand. The text form matters because it is what you copy into a forum post, an email, or a chat—and what you get back when someone shares a schematic with you.

---

## What a `.fcd` file is

A `.fcd` file is a **plain text** description of a drawing. Each line is a short command: a line, a rectangle, a library symbol, a label, and so on.

That is why FidoCAD drawings travel so well: you can select the whole drawing, copy it, and paste the text into a message. The recipient pastes it back into FidoCAD (or FidoRust) and sees the same schematic or board.

A typical file starts like this:

```text
[FIDOCAD]
```

or with a title:

```text
[FIDOCAD My amplifier]
```

Everything after that header is the drawing itself.

---

## How the drawing is written

### Coordinates and size

Positions use whole numbers only. One unit is 127 micrometres (about 5 mils). That resolution is fine for schematics and for most hobby PCBs.

### Layers

A drawing is a stack of transparent sheets. Each object sits on one layer. Lower indices are drawn first; higher indices sit on top.

FidoRust does **not** keep a fixed list of layers in the program. Each file carries its own layer table: name, colour, and whether the layer is shown. That table is written as `LD` lines (Layer Definition), described below.

Every object sits on one of these layers. For most opcodes the layer is a number at the end of the line; if it is missing, the object is on layer **0**.

A **component instance** (`MC`) is special. If the line **ends with a layer number** (including `0`), the instance is a single object on that layer: inner artwork is painted onto it. If the layer number is **omitted**, the instance uses the layers stored in the symbol definition (classic FidoCAD): parts can sit on different project layers, so colours and overlap follow those layers.

### Drawing commands you will see

You do not need to memorise these. They are listed so that a pasted block looks familiar when you open it in a text editor.

| Code | Meaning |
|------|---------|
| `LD` | Layer definition (name, colour, visibility) |
| `CN` | Common-node component name (project table; omitted when empty) |
| `PS` | Project settings (grid, snap, hide origin) |
| `PD` | Per-tool drawing defaults (one line per tool) |
| `LI` | Straight line |
| `RV` / `RP` | Empty / filled rectangle |
| `EV` / `EP` | Empty / filled ellipse |
| `PV` / `PP` | Empty / filled polygon |
| `BE` | Curve (Bézier) |
| `PN` | Pin: a small dot that marks a point (`PN x y [layer]`) |
| `SA` | Electrical junction (connection dot) |
| `TE` | Simple text (old style) |
| `TY` | Normal text (size, angle, font, layer) |
| `PL` | PCB track (with width) |
| `PA` | PCB pad |
| `LB` | Ties a label to the component, pad or pin it names |
| `MC` | Library component (FidoCAD opcode; historically called a “macro”). Optional trailing layer: present → instance belongs to that layer; absent → use the definition’s layers. |

A small complete example:

```text
[FIDOCAD Simple divider]
LD 0 0 0 1 Schematic
PD LI 25
PD BE 25
PD RV 25 0
PD EV 25 0
PD PV 25 0
PD TY 4 3 0 *
PD PL 4
PD PA 18 18 8 0
PS 5 5 5 5 1 1 1
MC 40 30 0 0 080
LI 40 30 80 30
SA 40 30
SA 80 30
TY 50 20 4 3 0 0 0 * R1
```

This is a resistor from the standard library, a wire, two junctions, and the label `R1`.

### Libraries (`.fcl`)

Component collections are separate `.fcl` files (`[FIDOLIB]` header, `[key Display name]` entries). They use the same drawing commands inside each component definition. When you place a component, the `.fcd` stores only a short reference (`MC x y rot mir name`), not the whole artwork.

FidoRust keeps a **project library** and any number of **user libraries**:

- **Project library** — stored in the `.fcd` itself as a trailing `[FIDOLIB project]` block. Always present in the UI; clearing it splits instances and empties the slot.
- **User libraries** — created in the app or imported from `.fcl` files, stored on this device (not in the drawing file). There is no default local library.

A project-library block looks like this:

```text
[FIDOCAD]
LI 20 20 40 20
MC 20 20 0 0 project.C01
[FIDOLIB project]
[C01 New component]
LI 100 100 120 100
```

Components can be grouped in **sections**, with the `{Category}` lines of `.fcl` files. A component belongs to the last `{…}` line above it, so the ones outside every section come first. A section with no component is kept:

```text
[FIDOLIB project]
[C01 Loose component]
LI 100 100 120 100
{Power supply}
[C02 Regulator]
LI 100 100 120 100
{Empty section}
```

The drawing parser **stops** at a following `[FIDOLIB` / `[FIDOCAD` header, so the library primitives are not ingested into the sheet. The `[FIDOLIB project]` block is written so FidoRust keeps the definitions; older tools skip the unknown header.

User libraries are a catalog on this device. Placing a user-library component copies its definition (and nested user-library children) into the project library; the drawing stores `MC project.KEY`. Built-in components stay as live `MC` references. Opening an older file that still names `stem.key` resolves it from the loaded user libraries; saving copies those definitions into the project block.

---

## Layer definitions (`LD`)

FidoRust writes one `LD` line per layer, immediately under the `[FIDOCAD]` header, before any drawing commands.

```text
LD <r> <g> <b> <visible> [a] <name…>
```

- `r`, `g`, `b`: colour components, 0–255
- `visible`: `1` shown on screen, `0` hidden
- `a`: optional alpha, 0–255. Omitted means fully opaque (`255`). Written only when the layer is translucent.
- `name`: the rest of the line (spaces allowed)
- the layer **index** is the order of the `LD` lines (the first is 0, drawn underneath)

FidoRust always writes the full table when you save.

Example:

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
LD 0 80 200 1 Bottom copper
LD 200 40 40 0 Top copper
LI 20 40 180 40 1
```

Here layer 1 is named “Bottom copper” and is blue; layer 2 is hidden.

You can add, rename, recolour, hide, reorder, and delete layers in the Layers panel. Reordering changes both the `LD` order and the layer numbers on objects, so the file stays consistent.

There is no per-layer print flag.

### Files that have no `LD` lines

Older drawings (forum pastes, files saved before this format) have no layer table. When FidoRust opens them it starts from the four familiar sheets (English names in the file; the UI shows them in the current language):

| Layer | Name | Colour |
|------:|------|--------|
| 0 | Schematic | Black |
| 1 | PCB copper side | Blue |
| 2 | PCB component side | Green |
| 3 | Silkscreen | Teal |

If an object uses a higher index — including geometry inside a component that keeps its definition layers — extra sheets are added (`Layer 5`, `Layer 6`, …) using the same repeating colour palette. The next save writes `LD` lines for whatever the document actually has.

If the file **does** contain `LD` lines, those lines replace this fallback entirely.

A new empty document starts with the same four layers and writes them as `LD` on the first save.

### Opening the file elsewhere

Programs that do not know `LD` typically skip the unknown line and still load the geometry. Objects keep their layer numbers; names, colours, and visibility apply only where `LD` is understood.

---

## Common nodes (`CN`)

Some schematic symbols stand for the same electrical node even when no wire is drawn between them (earth, circuit common, a supply rail). FidoRust stores that as a **project-level list of name groups**, not as extra lines on the drawing.

```text
CN <component-name>[ | <component-name>…]
```

- One `CN` line per node. Names on the same line share that node. Separate lines are separate nodes.
- The name is the same string as on `MC` (`045` for the standard library, `project.C01` otherwise). Names may contain spaces; `|` separates members of a group.
- Written immediately under the `LD` table, before sheets and `PS`.
- Written only when the list is not empty, so older files stay unchanged until you mark a symbol.
- The list is shared by every sheet.

FidoRust Pro’s circuit view treats every instance of every name in a group as one node. The free editor keeps the lines on round-trip and does not interpret them.

Example:

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
CN 045
CN project.Rif70 | project.Rif601
PS 5 5 5 5 1 1 1
MC 40 30 0 0 045
MC 120 80 0 0 045
MC 20 40 0 0 project.Rif70
MC 80 40 0 0 project.Rif601
```

A lone `CN 045` is the old form: every instance of that name is one node. Programs that do not know `CN` skip the unknown line and still load the geometry. Saving from those programs drops the list.

---

## Labels of components, pads and pins (`LB`)

The name of a component instance, a PCB pad or a pin is a normal text (`TY`) on the drawing. FidoRust keeps an association between the two: select the object and press Enter to create its label, or to edit the one it has. The label can be moved, styled and put on any layer like any other text, and it is printed and exported.

```text
LB <number>
```

- Written on the line right after the `MC`, `PA` or `PN`, and again right after the text that names it. The two lines with the same number form the pair.
- Written only for associated objects and texts, so everything else is stored exactly as before.
- Numbers start from 1 in each sheet, component definition and clipboard fragment. They are assigned again on every save.
- An object has one label and a label names one object. If a number is repeated, the first object and the first text with it are the pair. A number without its other half is ignored, and so is an `LB` line in any other place.
- Deleting the label or the object ends the association. The other one stays on the drawing.
- Names tie the sheets of a project together: pin `1` of the component `TR1` on the schematic and pad `1` of the component `TR1` on the board are the same terminal. Pins or pads of one component with the same name, or with none, are interchangeable.

Example:

```text
MC 40 30 0 0 080
LB 1
TY 60 28 4 3 0 0 0 * R1
LB 1
PN 20 30
LB 2
TY 24 28 4 3 0 0 3 * TP1
LB 2
```

The association has its own lines so that `MC`, `PA` and `TY` lines stay exactly as older programs expect them. Programs that do not know `LB` skip the unknown lines and still show the object and its label as separate things. Saving from those programs drops the association. `PN` is a FidoRust command too: programs that do not know it do not show the pin.

---

## Project settings (`PS`)

FidoRust writes one `PS` line per sheet, after the layer table, any `CN` lines, and the `PD` table.

```text
PS <gridX> <gridY> <snapX> <snapY> <showGrid> <snapEnable> <hideOrigin>
```

- `gridX`, `gridY`: grid pitch in drawing units, 1–40 (default `5`)
- `snapX`, `snapY`: snap pitch in drawing units, 1–20 (default `5`)
- `showGrid`: `1` draw the grid, `0` hide it
- `snapEnable`: `1` snap coordinates while drawing, `0` free placement
- `hideOrigin`: `1` hide the red origin handle on components, `0` show it (project-wide; taken from the first `PS`)

Trailing fields may be omitted; missing values keep the defaults above. Older files may still have two extra fields (`strokeHundredths`, `filled`); those seed every schematic stroke and every shape fill when the file has no `PD` lines.

Example:

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
LD 0 80 200 1 Bottom copper
PD LI 25
PD BE 25
PD RV 25 0
PD EV 25 0
PD PV 25 0
PD TY 4 3 0 *
PD PL 4
PD PA 18 18 8 0
PS 10 10 5 5 1 1 1
LI 20 40 180 40 1
```

### Files that have no `PS` line

Older drawings have no project-settings line. FidoRust opens them with the defaults above (grid and snap 5, grid and snap on, origin hidden). The next save writes `PD` and `PS`.

Programs that do not know `PS` skip the unknown line and still load the geometry.

FidoRust always writes `PS` when you save. Clipboard fragments and library definitions do not include it.

---

## Drawing defaults (`PD`)

FidoRust writes one `PD` line per drawing tool, after `CN` and before the first sheet. Each type of stroke has its own thickness (hundredths of a drawing unit). Changing a thickness redraws every existing object of that type.

```text
PD LI <strokeHundredths>
PD BE <strokeHundredths>
PD RV <strokeHundredths> <filled>
PD EV <strokeHundredths> <filled>
PD PV <strokeHundredths> <filled>
PD TY <sy> <sx> <style> <font>
PD PL <width>
PD PA <dx> <dy> <hole> <style>
```

- `LI` / `BE`: schematic line and Bézier thickness
- `RV` / `EV` / `PV`: outline thickness and default fill (`1` filled, `0` outline) for new rectangles, ellipses, and polygons
- `TY`: default text height, width, style bits, and font (`*` = Courier Prime; spaces in the name are written as `++`)
- `PL`: default PCB track width
- `PA`: default pad size, hole, and style (`0` oval, `1` rectangular, `2` rounded)

Trailing fields may be omitted. The same kind repeated: the last line wins. Unknown kinds are skipped. Clipboard fragments and library definitions omit `PD`.

A file without `PD` that still has the old `PS` stroke/fill fields applies those values to every schematic stroke and every shape fill.

---

## Sheets (`FIDOSHEET`)

A project can contain more than one drawing sheet. Layers and the project library are shared; each sheet has its own primitives and its own grid/snap (`PS` grid/snap fields). Hide-origin is project-wide (first `PS`). Drawing defaults (`PD`) are project-wide.

```text
[FIDOSHEET <name>]
```

The name is the tab label (`Foglio 1`, `Schema`, …). `]` is not allowed in the name.

A file with **no** `FIDOSHEET` header is a single sheet named `Foglio 1` (legacy). FidoRust writes `FIDOSHEET` only when there are two or more sheets.

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
PD LI 25
PD BE 25
PD RV 25 0
PD EV 25 0
PD PV 25 0
PD TY 4 3 0 *
PD PL 4
PD PA 18 18 8 0
[FIDOSHEET Foglio 1]
PS 5 5 5 5 1 1 1
LI 20 40 180 40
[FIDOSHEET PCB]
PS 10 10 5 5 1 1 1
PL 20 40 80 40 5
[FIDOLIB project]
```

Programs that do not know `FIDOSHEET` skip the header line (it starts with `[`) and will merge extra-sheet primitives into one drawing.

---

## Practical takeaways

1. **Sharing schematics** still works as copy-and-paste of FidoCAD text.
2. **Objects keep their layer numbers** in every `.fcd` file.
3. **Names, colours (including RGBA), and visibility** travel with the drawing as `LD` lines under the header.
4. **Grid and snap** are per sheet (`PS`). **Hide-origin** is project-wide (first `PS`). **Per-tool defaults** travel as `PD` lines.
5. **A file without `LD`** opens with the four classic layers (plus extras if needed).
6. **A file without `PS`** opens with the usual grid/snap defaults.
7. **A file without `PD`** uses code defaults, or the old `PS` stroke/fill fields when present.
8. **A file without `FIDOSHEET`** is one sheet. Two or more sheets are written as `[FIDOSHEET name]` blocks after the layer table.
9. FidoRust always writes `LD`, `PD`, and `PS` when you save.
