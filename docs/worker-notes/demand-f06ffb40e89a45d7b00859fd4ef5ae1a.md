Start: check state of Ada 6 functions (circular_sector, circular_segment, hollow_rectangle, i_shape, semicircle, tee) vs base.
Found: hollow_rectangle,i_shape,tee exist in Ada Formed; missing circular_sector, circular_segment, semicircle. Adding to Formed + tests + docs.
Wrote Circular_Sector/Segment/Semicircle in Formed; next: coverage test, shape test, docs
Ada tests build; fixing: shape test nan parse (done), docs/ada.md missing ### sections for Formed shapes, triangle f32 cx fail
docs/ada.md: added 18 entries, trimmed Not-in list
Ada tests pass (except gate-created target files). Next: CHANGELOG, check excel/xll pending lists
