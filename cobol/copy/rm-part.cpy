      *> rm_sections_part (88 bytes) and rm_sections_part_f32 (44 bytes).
      *> Put them in an OCCURS table of your own for a composite section.
       01 RM-PART.
          05 RM-PART-SHAPE  BINARY-LONG UNSIGNED.
          05 FILLER         PIC X(4).
          05 RM-PART-PARAM  COMP-2 OCCURS 6 TIMES.
          05 RM-PART-DX     COMP-2.
          05 RM-PART-DY     COMP-2.
          05 RM-PART-ANGLE  COMP-2.
          05 RM-PART-WEIGHT COMP-2.
       01 RM-PART-F32.
          05 RM-PARTF-SHAPE  BINARY-LONG UNSIGNED.
          05 RM-PARTF-PARAM  COMP-1 OCCURS 6 TIMES.
          05 RM-PARTF-DX     COMP-1.
          05 RM-PARTF-DY     COMP-1.
          05 RM-PARTF-ANGLE  COMP-1.
          05 RM-PARTF-WEIGHT COMP-1.
