# One step a setting, and Compress history (2026-12-06)

A run of small moves on one control fills the History panel with rows
that say the same thing: four "Vignette" rows and two "Grain" rows in a
row, none of them saying what changed, each costing one of the fifty
places the history keeps. darktable answers this with "compress
history stack", one entry a module at its final state. This does the
same for greycard's history, a setting at a time, and makes the steps
it compresses one setting each to begin with. What a row says is left
as it is; that is a separate request.

## What a setting is

`greycard_edit::setting` says which settings two edits differ in, by
where each sits in the edit as JSON, as the sparse writer's rules go by
path ([states that are never rewritten](724-states-that-are-never-rewritten.md)):
the Exposure is `light/exposure`, a mask's Exposure
`adjustments/#7/look/light/exposure`. A field added later is a setting
of its own with nothing to list, and `moved` names every field of the
edit, so a new one does not compile until it is one or is said to be
none (the process, the schema's version, and the placing are none).

The path stops at a value that is no object or list; at an object
whose keys differ between the two edits or whose `kind` or `mode`
does, since a tagged enum's variant or a field left out at its default
makes its fields mean nothing apart; and at a list, but for a list of
items by `id` (the masks, the repair patches), which is looked into
item by item. A list of those whose ids differ (an item added, removed
or reordered) is *structural*: the other settings' paths go through
it. The geometry and the camera profile are one setting each, since a
turn, a straighten, or a perspective refits the crop, and a profile
brings its tone curve.

`put_back` makes an edit with some settings at another edit's values,
by the same paths, and is what Compress history builds its states from.
A test moves every leaf of an edit with a mask, a patch, a crop, a
custom white balance, and the fields left out at their defaults, one at
a time: each move is found, and putting back what was found makes
either edit of the other exactly.

## One step a setting

The save timer records the panel once it has rested for `SAVE_MS`, so
the Exposure and then the Shadows moved within 800 ms were one step,
named "Light". Now `schedule_save`, which every change to the panel
goes through, keeps the panel as the last change left it and what that
change moved. When a change moves a setting the one before it did not,
the panel as it was is recorded first, as the rest would have recorded
it. A setting that holds or is held by one the change before moved is
the same one: a drag of the Temperature off As shot moves the white
balance's mode at its first move, one setting, and its temperature
after, a setting inside it; compared for equality, that drag was two
steps, which two of the white balance's tests caught. A slider dragged moves the same setting at every move and
is still one step at its last value; a change that moves several at
once (a section's Reset, Auto, a picked white) is one step too. A
pause of `SAVE_MS` still ends a step, so two runs on one slider a
second apart are two.

What the panel was is a step only on the state it was made over: the
frame, its current state's id, how many states its line has, and which
is current, all as they were. An undo back to the state a change was
made over (its record of the panel first) leaves the id as it was and
the count not; without the count, the next change recorded the panel
from before the undo again, which the test caught.

The panel was already read at every change, for the history's and the
sections' Reset to Original; it is now read once there and handed to
both. What the step adds is the comparison of that edit with the last
one, section by section with `==` first, so a slider's move costs the
one section's JSON. A mask's change costs that mask's, its strokes and
all, which was not timed.

## Compress history

In the frame's menu, above Clear history, on the open frame's version
on screen. Each setting is left with one step, its last value's, even
where its steps stood among other settings': Exposure, Shadows,
Exposure, Saturation, Shadows, Exposure is three steps. Chosen against
darktable's, which keeps the module's place: the settings go in the
order each last moved, so the newest row is still the setting touched
last and Undo after the compress takes back the setting moved most
recently. A setting a run moves and brings back where it started goes
with its steps.

It works on the history below the current state, a run at a time
between the states it leaves where they are: the first one, the
current one, one an export or a hand-over was made from, one a job
still to finish holds (as a switch flipped back keeps them), one
waiting on the frame's shape, and either side of a step with words of
its own (a preset, a sync, a paste, a snapshot restored) or of a
structural one. Each of those is one act on many settings or one the
others hang on; an Exposure before a preset and one after it stay two
steps. A run is left alone unless it comes out shorter, so a second
compress does nothing, and the menu greys the item out.

The states a run comes to are made anew, settings only, nothing
rendered: each is the run's last state with the settings still to move
put back at the run's first state's values, the last of them the state
that ends the run, which stays with its id. With every setting put
back the result must be the first state again, or the run is left as
it is. A new state's id hangs off the state before it, as a step's
does; no state left in place changes its id, so the picture and the
records on states stay. Each state taken out leaves a tombstone, as
[Clear history](760-clear-history.md)'s do, and the snapshots and what
was undone stay.

Undo right after takes the compress back whole, its tombstones lifted;
Redo puts the compressed history back as it was rather than computing
it again. Both are held as Clear history's are, for the session, and
gone at a step, a move through the history, or a join.

## The join

A compressed copy and the copies of the sidecar that still have the
steps meet in the usual ways
([one frame in two places](233-one-frame-in-two-places-the-sidecar-on-both-copies.md)):

- The routine case, the other computer's copy untouched since: it is
  behind by its revisions, and takes the compressed copy whole. A join
  either way is the compress, with nothing recorded again.
- The other copy edited since and saved before the compress was: the
  compressed copy is the newer, its history first, the other's edit
  after it, and its current reconciled, as for any two copies edited
  apart.
- The other copy edited since and saved after: it is the newer. The
  tombstones take the old steps out of it, its edit is kept, and the
  compressed states come in as the older copy's own branch, its
  current recorded again at the branch's end and the newer's
  reconciled after it. The new states hang off a state the other copy
  has, but the states after them were made from the states taken out,
  so the join cannot tell them from an edit made apart. Nothing is
  lost and nothing taken out comes back; the history reads as two
  copies edited apart, which they were. A look renamed meets the same
  join (§724). Rewriting the parents of the states after a run, to
  chain them through it, was considered and left: a state's parent is
  what it was made from, and two copies would then hold one state
  with two parents.
- A third copy with the old steps, met after the first two joined:
  the tombstones travelled, and nothing taken out comes back.

The join's checks ([§757](757-history-capped-at-the-read-and-the-join-checked.md))
run on each of these pairs. As for Clear history, 0.13 ignores the
tombstones, so there the old steps can come back from a stale copy;
the edit is never lost.

## Tests

In `greycard-edit`: the settings' paths, the masks and patches by id,
a structural change, the whole sections, `put_back`, and every leaf of
a populated edit moved and put back; a compress of the six steps above,
with the ids, the parents, and the tombstones; a history with nothing
to compress; a setting brought back; the preset, the export, the job,
and the mask added each staying where they are; undone steps and
snapshots kept; Undo and Redo twice over; a compress saved and read
back; and the four joins, with the join's checks. In the window: two
sliders within the rest are two steps and one slider is one, a rest
splits a run, and an undo between leaves nothing stale to record; and
the frame menu's Compress history, greyed out on a fresh frame, then
compressing, undone, and redone.

## Left open

- A slider held still for `SAVE_MS` in the middle of a drag still
  makes two steps, as it did. A flag raised while a pointer is down
  on any control that drags would make it one, at the cost of every
  such control raising it.
- What a row says for a step that moved several controls of one
  section ("Light") is unchanged; one step a setting makes that rare
  outside a compress.
- The comparison at each change was not timed on a mask with many
  brush strokes.
- The language catalogs have the new menu item missing until the
  catalogs are next merged.
