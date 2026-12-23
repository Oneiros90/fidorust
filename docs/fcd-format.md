# The `.fcd` format

A `.fcd` file is a drawing written as plain text, one short command per line. That is why FidoCAD drawings travel so well: copy the text into a forum post, an email or a chat, and whoever pastes it back into FidoCAD or FidoRust sees the same schematic or board.

This guide describes the lines that FidoRust reads and writes. The ones that [the original FidoCAD](https://www.enetsystems.com/~lorenzo/fidocad.asp) does not have are marked with ★: older programs skip them and still show the drawing, but lose them when they save it.

A small complete drawing:

```text
[FIDOCAD Simple divider]
LD 0 0 0 1 Schematic
PD LI 25
PD BE 25
PD RV 25 0
PD BV 25 0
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

This is a resistor of the standard library, a wire, two junctions and the text `R1`.

## Structure

| Lines | What they are |
|-------|---------------|
| `[FIDOCAD]` or `[FIDOCAD <title>]` | Header. What comes before it is ignored, such as the rest of an email |
| `LD` ★ | [Layers](#layers-ld), one per line |
| `CN` ★ | [Common nodes](#common-nodes-cn), if there are any |
| `PD` ★ | [Defaults](#drawing-defaults-pd) of each drawing tool |
| `PS` ★ | [Grid and snap](#sheet-settings-ps) of the sheet |
| `LI`, `MC`, `TY`, … | [Objects](#objects), from the bottom to the top |
| `[FIDOSHEET <name>]` ★ | Another [sheet](#sheets-fidosheet), with its `PS` line and its objects |
| `[FIDOEXT pcb]` ★ | Lines that FidoRust keeps as they are, up to the next `[…]` line |
| `[FIDOLIB project]` ★ | The [project library](#libraries), up to the end |

FidoRust always writes `LD`, `PD` and `PS` when it saves. Copied objects have only the header, and components in a library only their objects.

A line that FidoRust does not know is skipped and lost on the next save. The commands are read in upper or lower case.

## Objects

Coordinates are whole numbers. One unit is 127 µm (5 mils), `x` grows to the right and `y` downwards.

`[layer]` is the number of a [layer](#layers-ld), and is only written when it is not 0. Where two commands share a line, the first draws the outline and the second a filled shape.

| Line | Object |
|------|--------|
| `LI x1 y1 x2 y2 [layer]` | Line |
| `RV` / `RP` `x1 y1 x2 y2 [layer]` | Rectangle, by two opposite corners |
| `EV` / `EP` `x1 y1 x2 y2 [layer]` | Ellipse, by two opposite corners of the box around it |
| `PV` / `PP` `x1 y1 x2 y2 … [layer]` | Polygon, with any number of points. The original FidoCAD reads up to 10 |
| `BE x1 y1 x2 y2 x3 y3 x4 y4 [layer]` | Bézier curve: start, two control points, end |
| `SA x y [layer]` | Connection: the dot where wires join |
| `PN x y [layer]` ★ | Pin: a point where wires can connect |
| `TY x y sy sx angle style layer font text` | Text |
| `TE x y text` | Text in the old simple style |
| `PL x1 y1 x2 y2 width [layer]` | PCB track |
| `PA x y dx dy hole style [layer] [access]` | PCB pad |
| `BV` / `BP` `x1 y1 x2 y2 [layer]` ★ | PCB board, by two opposite corners |
| `MC x y rotations mirrored name [layer]` | [Component](#components-mc) |
| `LB number` ★ | Ties a [label](#labels-lb) to the object it names |

- **Text**: `sy` and `sx` are the height and the width of a character, `angle` is in degrees. `style` adds 1 for bold, 2 for italic and 4 for mirrored: the text turns by its angle, counterclockwise, and then is mirrored. In `font`, `*` is the standard font and `++` a space.
- **Pad**: `style` is 0 for oval, 1 for rectangular and 2 for rounded. `access` ★ is the side where tracks can reach the pad: 0 (or missing) both, 1 the solder side, 2 the component side.

### Components (`MC`)

A component is a reference to a library, not a copy of its artwork. `name` is the key alone for the standard libraries (`080`), otherwise the file of the library and the key (`project.C01`). `rotations` counts the clockwise quarter turns, and `mirrored` is 1 when the component, after turning, is mirrored.

Without `[layer]`, each part of the component is on its own layer, the one it has in the library: this is how the original FidoCAD works. With it ★, even when it is 0, the whole component is on that layer.

### Labels (`LB`)

The name of a component, a pad or a pin is an ordinary text. The two are tied by an `LB` line right after each of them, with the same number:

```text
MC 40 30 0 0 080
LB 1
TY 60 28 4 3 0 0 0 * R1
LB 1
```

- An object has one label, and a label names one object. If a number is repeated, the first object and the first text with it are the pair.
- A number without its other half is ignored, and so is an `LB` line in any other place.
- Numbers start from 1 in each sheet, in each component of a library and in what is copied. They are assigned again on every save.
- Deleting either one leaves the other on the drawing.
- Names tie the sheets of a project together: pin `1` of the component `TR1` on the schematic and pad `1` of the component `TR1` on the board are the same terminal. Pins or pads of a component with the same name, or with none, are interchangeable.

## Layers (`LD`)

```text
LD <red> <green> <blue> <visible> [alpha] <name>
```

A layer is a transparent sheet that has a name and a colour. The first `LD` line is layer 0, drawn below the others, and there can be 256. Colours go from 0 to 255, `visible` is 1 or 0. `alpha` goes from 0 to 255 too. It is only written when the layer is not opaque, or when the name begins with a number up to 255, which would be taken for it: `LD 0 0 192 1 255 2 copper`.

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
LD 0 80 200 1 Bottom copper
LD 200 40 40 0 Top copper
LI 20 40 180 40 1
```

Here the line is on “Bottom copper”, which is blue. “Top copper” is hidden.

A file without `LD` lines, such as an older one, has the four layers of FidoCAD:

| Layer | Name | Colour |
|------:|------|--------|
| 0 | Schematic | Black |
| 1 | PCB copper side | Blue |
| 2 | PCB component side | Green |
| 3 | Silkscreen | Teal |

If its objects use higher numbers, also inside a component, there are more layers: `Layer 5`, `Layer 6` and so on. FidoRust shows these names in the language of the interface.

## Drawing defaults (`PD`)

One line for each drawing tool:

```text
PD LI <stroke>
PD BE <stroke>
PD RV <stroke> <filled>
PD BV <stroke> <filled>
PD EV <stroke> <filled>
PD PV <stroke> <filled>
PD TY <sy> <sx> <style> <font>
PD PL <width>
PD PA <dx> <dy> <hole> <style>
```

- `stroke` is in hundredths of a unit. It is the thickness of all the objects of that kind, not only of the next ones.
- `filled` is 1 if new shapes are filled.
- The others are the text, the track width and the pad that the tools start from.

Fields can be missing from the end, and a line that repeats a kind takes the place of the one before.

## Sheet settings (`PS`)

```text
PS <gridX> <gridY> <snapX> <snapY> <showGrid> <snapEnable> <hideOrigin>
```

| Field | Values | Default |
|-------|--------|--------:|
| `gridX`, `gridY`: distance between the lines of the grid | 1–40 | 5 |
| `snapX`, `snapY`: step of the coordinates while drawing | 1–20 | 5 |
| `showGrid`: the grid is visible | 0, 1 | 1 |
| `snapEnable`: the step is in use | 0, 1 | 1 |
| `hideOrigin`: the red handle on the origin of components is hidden | 0, 1 | 1 |

`hideOrigin` is for the whole project, and the first `PS` line decides it. Fields can be missing from the end.

Files of the first versions of FidoRust have two more fields, a stroke and a filled flag. They are the defaults of every shape when the file has no `PD` lines.

## Common nodes (`CN`)

Some symbols are the same electrical node without a wire between them, such as earth or a supply rail. Each `CN` line is a node, with the names of its components as they are in `MC` lines:

```text
CN 045
CN project.Rif70 | project.Rif601
```

All the components named `045` are one node, and all those named `project.Rif70` or `project.Rif601` are another one, on every sheet. Only the circuit view of FidoRust Pro makes use of it.

## Sheets (`FIDOSHEET`)

A project can have more than one sheet. Each has its name, its objects and its `PS` line. Layers, defaults, common nodes and the project library are shared.

```text
[FIDOCAD Dual rail]
LD 0 0 0 1 Schema
PD PL 4
[FIDOSHEET Schematic]
PS 5 5 5 5 1 1 1
LI 20 40 180 40
[FIDOSHEET Board]
PS 10 10 5 5 1 1 1
PL 20 40 80 40 5
```

The headers are only written when there are two sheets or more: a file without them has one sheet, called `Foglio 1`. A name cannot contain `]`. Older programs show the objects of all the sheets in one drawing.

## Libraries

A library is a `.fcl` file, with the same objects as a drawing:

```text
[FIDOLIB My library]
[C01 Loose component]
LI 100 100 120 100
{Power supply}
[C02 Regulator]
LI 100 100 120 100
{Empty section}
```

`[key name]` opens a component, whose origin is the point 100, 100. The key has no spaces, dots or brackets; the name can have them, as in `[C03 Relay [5V]]`. `{name}` opens a section: a component belongs to the last one above it, so those outside every section come first.

- **Built-in libraries** come with FidoRust, and drawings refer to them.
- **User libraries** are created in the app or imported from `.fcl` files. They stay on the device: placing one of their components copies it into the project library, together with the ones it is made of.
- **The project library** is saved at the end of the drawing, in a `[FIDOLIB project]` block. Whoever opens the drawing has all it needs.

A file that refers to a user library (`MC … stem.key`) still opens if that library is on the device. Saving it copies the components into the project library.
