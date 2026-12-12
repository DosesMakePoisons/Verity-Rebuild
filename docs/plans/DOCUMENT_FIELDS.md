# Saved fields for the first non-text Document build

This is the planning table for the foundation subset of Document decision 39 and Record need 6. Kind and field numbers below are allocated for this slice. Record owns publication of the complete E1 format and the on-disk writer. Additional kinds require a table extension. The trial's private encodings do not define the save format.

Snapshot payload carries the spent counter (Whole, 2 through 2^53−1), followed by entries in ascending identity, beginning with entry 0. Each entry is Group(identity Whole, kind Whole, own Group, lists List). Field numbers below are one-based positions within their group. Every list slot is present even when empty. Document validates raw rows before indexing them. A list reference is a Whole identity of the stated kind.

| Kind | Own fields in order | Lists in order |
|---|---|---|
| 1 Project, identity 0 | 1 title Text, 2 author Text, 3 language Text, 4 extensions | 1 dockets List(Docket id), ordered, at least one |
| 2 Docket | 1 name Text, 2 facing Whole, 3 first page number Whole (1..999999), 4 anchor, 5 description, 6 extensions | 1 run List(Page id), 2 reading order List(Group(target id, after-paragraph id or Nothing)) |
| 3 Style, base identity 2 | 1 name Text, 2 basis Style id or Nothing, 3 formats List(Group(format number Whole, value)), 4 anchor, 5 description, 6 extensions | none |
| 4 Run page | 1 width Whole, 2 height Whole, 3 parent Page id or Nothing, 4 working format id or Nothing, 5 hidden List(Object id), 6 anchor, 7 description, 8 extensions | 1 objects List(Object id), back to front |
| 5 Asset | 1 fingerprint Bytes (32), 2 label Text, 3 anchor, 4 description, 5 extensions | none |
| 6 Imported format reference | 1 asset id, 2 hidden Whole (0 or 1), 3 anchor, 4 description, 5 extensions | none |
| 7 Working page format | 1 original Imported format reference id or Nothing, 2 border width Whole (nonnegative exact units), 3 anchor, 4 description, 5 extensions | none |

An anchor is Text or Nothing. A description is Text, initially empty. Extensions are a List of Group(package name Text, data name Text, payload Bytes) ordered by the pair of names. Preserve every byte. Ordinarily created things start with no anchor and empty extensions. Only the three fields explicitly marked as optional links in page/style rows, the optional working-format original, optional after-paragraph identity and anchors accept Nothing. Heights and widths are positive Numbers lengths. Facing values 1, 2, 3 denote single, first right, first left. Single stores no second side field.

The thirteen base-style formats occur once each, in this order. 1 family Text, 2 size Whole, 3 weight Whole, 4 slant Whole (1 upright, 2 slanted), 5 language Text, 6 alignment Whole (1 start, 2 end, 3 centre, 4 justified), 7 leading Whole, 8 start indent Whole, 9 end indent Whole, 10 first-line indent Whole, 11 space before Whole, 12 space after Whole, 13 hyphenation Whole (0 off, 1 on). Fmt 1 supplies ranges. The base has no basis. Plain text, names and extensions follow Obj 5, 6 and 12. Page parent, hidden objects, reading order and object list are empty in this build's creation path. The foundation reader must explicitly reject unsupported populated forms until their rules are implemented.

A page's owner and position come solely from its docket run. Docket position and membership come solely from the order on project entry 0. A nonzero project row supplies no docket memberships. The format's users, the selection/exclusion preview, membership of a variation and the whole-project page view each derive from those stored facts. The last three kinds belong to this project by presence. Each imported reference binds one asset, each variation retains the original link and every linked page names exactly one working definition. Record keeps the original asset payload available under its fingerprint while referenced, including when hidden. A read-only import can be made or removed by reversible writes; a change to its asset binding under the same identity is invalid. No original bytes are re-encoded by Document.

An own-value write carries the complete earlier and new own groups. A list splice carries its earlier and new items, a made or removed row all its fields and lists. Record snapshots retain the spent counter outside entry 0. It is never an own-value write. This table describes Document values; Record adds its own snapshot reason, actor roll, framing and seals.

Kind is a separate saved field. Own writes name the identity and the earlier and new own fields of its kind. The optional original of Kind 7 is such a field. Document checks its earlier value against the current working row, including when a preceding write in the same replay group changed it. For Kind 6, changing own field 1 by Own or by removing and remaking the reference under its identity in one group with a different asset gives `does_not_fit` on that identity. Own field 2 is editable.

## Foundation projection and recovery

The Record reader checks every slot below before making a typed row. A noncanonical populated value in any listed slot returns Record's `field_not_supported` and preserves the last verified document. Entries in the table are one-based within the named group. Every field supported by a later feature needs its own Document representation and acceptance case before Record admits its populated form.

| Kind | Own fields with required foundation value | Lists with required foundation value |
|---|---|---|
| Kind 1 Project | 4 extensions = empty list | |
| Kind 2 Docket | 4 anchor = Nothing, 5 description = empty text, 6 extensions = empty list | 2 reading order = empty list |
| Kind 3 Style | 2 basis = Nothing, 4 anchor = Nothing, 5 description = empty text, 6 extensions = empty list | |
| Kind 4 Run page | 3 parent = Nothing, 5 hidden = empty list, 6 anchor = Nothing, 7 description = empty text, 8 extensions = empty list | 1 objects = empty list |
| Kind 5 Asset | 3 anchor = Nothing, 4 description = empty text, 5 extensions = empty list | |
| Kind 6 Imported reference | 3 anchor = Nothing, 4 description = empty text, 5 extensions = empty list | |
| Kind 7 Working format | 3 anchor = Nothing, 4 description = empty text, 5 extensions = empty list | |

The same check applies to stored row values in journal writes. A non-base style whose basis is Nothing can reach Document and gives Brk 11 `basis_not_allowed`. Asset rows keep a 32-byte fingerprint in supported own field 1. Record checks it against the verified binding for the asset ID across updates, Undo, removal and recreation, including distinct records. Production Record acceptance must demonstrate that replay/reopen after deleting and recreating an asset under a different fingerprint stops at the last verified revision. Recreating that asset with the verified fingerprint remains eligible for ordinary Undo/Redo and other journal checks.

For a previously verified imported working definition, Record compares Kind 7 own field 1 with its verified association after the complete journal group. If the surviving working definition ends detached, Record returns `not_by_the_rules` and preserves the last verified revision and spent counter. A temporary change to the field that restores the association by that boundary passes this check. A standalone working definition may have Nothing in this slot.

In the typed foundation transport, only Kind 1 (docket order) and Kind 2 (page run) expose an order with entries. A nonempty `Row::order` on any other kind gives Document's `data_not_of_type` with the row identity. Its entries supply no links or memberships. Independent own fields still contribute their findings. The fixed-empty fields above are checked by Record before it constructs a typed row.

The Rust transport carries named write members. Own has `id, earlier, new`; List has `id, list, place, earlier, new`. The list number and zero-based place are independent. Made and Removed carry a complete Row with `order: Vec<Identity>`. The live read interface and its internal list representation do not add fields to this table.
