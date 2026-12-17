      *> Replay R records (tab separated: R, kind, item, case, args, status,
      *> results, name) through the C library. Numbers are the 64 bits of a
      *> double in hex; for kind f32 the value is a float held in a double.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. replay.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REC-FILE ASSIGN TO DYNAMIC W-PATH
               ORGANIZATION LINE SEQUENTIAL
               FILE STATUS IS W-FS.
       DATA DIVISION.
       FILE SECTION.
       FD REC-FILE.
       01 REC-LINE               PIC X(70000).
       WORKING-STORAGE SECTION.
       01 W-PATH                 PIC X(1024).
       01 W-FS                   PIC XX.
       01 W-TAG                  PIC X(4).
       01 W-KIND                 PIC X(3).
       01 W-ITEM                 PIC X(40).
       01 W-CASE                 PIC X(100).
       01 W-ARGS                 PIC X(60000).
       01 W-STATUS-TEXT          PIC X(4).
       01 W-RESULTS              PIC X(600).
       01 W-NAME                 PIC X(32).
       01 W-WANT-STATUS          BINARY-LONG.
       01 ST                     BINARY-LONG SIGNED.
       01 W-KINDCODE             BINARY-LONG.
       01 W-ROWS                 BINARY-LONG VALUE 0.
       01 W-FAILS                BINARY-LONG VALUE 0.
       01 W-ROWS-EDIT            PIC Z(8)9.
       01 W-END                  BINARY-LONG VALUE -1.
       01 W-END-TEXT             PIC X(12).
      *> one hex value
       01 W-HEX                  PIC X(16).
       01 W-U64                  BINARY-DOUBLE UNSIGNED.
       01 W-DOUBLE REDEFINES W-U64 COMP-2.
       01 W-U32                  BINARY-LONG UNSIGNED.
       01 W-SIGN                 BINARY-DOUBLE UNSIGNED.
       01 W-EXP                  BINARY-DOUBLE UNSIGNED.
       01 W-MANT                 BINARY-DOUBLE UNSIGNED.
       01 I                      BINARY-LONG.
       01 J                      BINARY-LONG.
       01 K                      BINARY-LONG.
       01 D                      BINARY-LONG.
       01 P                      BINARY-LONG.
      *> arguments of the row
       01 W-NARGS                BINARY-LONG.
       01 A-TAB.
          05 A                   COMP-2 OCCURS 3600 TIMES.
       01 A-BITS REDEFINES A-TAB.
          05 A-U                 BINARY-DOUBLE UNSIGNED OCCURS 3600 TIMES.
       01 F-TAB.
          05 FS                  COMP-1 OCCURS 3600 TIMES.
       01 F-BITS REDEFINES F-TAB.
          05 F-U                 BINARY-LONG UNSIGNED OCCURS 3600 TIMES.
      *> A float passed by value: its 32 bits in the low half of a COMP-2,
      *> because GnuCOBOL widens a COMP-1 argument to double.
       01 V-TAB.
          05 F                   COMP-2 OCCURS 3600 TIMES.
       01 V-BITS REDEFINES V-TAB.
          05 V-U                 BINARY-DOUBLE UNSIGNED OCCURS 3600 TIMES.
       01 N-COUNT                BINARY-DOUBLE UNSIGNED.
       01 N-TRI                  BINARY-DOUBLE UNSIGNED.
       01 N-SIDES                BINARY-LONG UNSIGNED.
       01 TRI-TAB.
          05 TRI                 BINARY-DOUBLE UNSIGNED OCCURS 3600 TIMES.
       01 PART-TAB.
          05 PT OCCURS 64 TIMES.
             10 PT-SHAPE         BINARY-LONG UNSIGNED.
             10 FILLER           PIC X(4).
             10 PT-V             COMP-2 OCCURS 10 TIMES.
       01 PART-BITS REDEFINES PART-TAB.
          05 PTB OCCURS 64 TIMES.
             10 FILLER           PIC X(8).
             10 PT-U             BINARY-DOUBLE UNSIGNED OCCURS 10 TIMES.
       01 PARTF-TAB.
          05 PART-SINGLE OCCURS 64 TIMES.
             10 PF-SHAPE         BINARY-LONG UNSIGNED.
             10 PF-U             BINARY-LONG UNSIGNED OCCURS 10 TIMES.
      *> output of the row, seen as doubles or as floats
       01 OUT-AREA.
          05 O-U                 BINARY-DOUBLE UNSIGNED OCCURS 24 TIMES.
       01 OUT-F REDEFINES OUT-AREA.
          05 O-F                 BINARY-LONG UNSIGNED OCCURS 48 TIMES.
       01 W-NOUT                 BINARY-LONG.
       01 W-NWANT                BINARY-LONG.
       01 W-LEN                  BINARY-LONG.
      *> every item must be seen, for f64 and for f32
       01 ITEM-NAMES.
          05 FILLER PIC X(30) VALUE "rectangle".
          05 FILLER PIC X(30) VALUE "circle".
          05 FILLER PIC X(30) VALUE "hollow_circle".
          05 FILLER PIC X(30) VALUE "hollow_rectangle".
          05 FILLER PIC X(30) VALUE "ellipse".
          05 FILLER PIC X(30) VALUE "hollow_ellipse".
          05 FILLER PIC X(30) VALUE "triangle".
          05 FILLER PIC X(30) VALUE "trapezoid".
          05 FILLER PIC X(30) VALUE "regular_polygon".
          05 FILLER PIC X(30) VALUE "circular_sector".
          05 FILLER PIC X(30) VALUE "circular_segment".
          05 FILLER PIC X(30) VALUE "semicircle".
          05 FILLER PIC X(30) VALUE "i_shape".
          05 FILLER PIC X(30) VALUE "i_shape_symmetric".
          05 FILLER PIC X(30) VALUE "channel".
          05 FILLER PIC X(30) VALUE "tee".
          05 FILLER PIC X(30) VALUE "angle".
          05 FILLER PIC X(30) VALUE "angle_equal".
          05 FILLER PIC X(30) VALUE "z_shape".
          05 FILLER PIC X(30) VALUE "polygon".
          05 FILLER PIC X(30) VALUE "composite".
          05 FILLER PIC X(30) VALUE "polygon_plastic".
          05 FILLER PIC X(30) VALUE "torsion_circle".
          05 FILLER PIC X(30) VALUE "torsion_hollow_circle".
          05 FILLER PIC X(30) VALUE "torsion_ellipse".
          05 FILLER PIC X(30) VALUE "torsion_equilateral_triangle".
          05 FILLER PIC X(30) VALUE "torsion_rectangle".
          05 FILLER PIC X(30) VALUE "torsion_thin_wall_closed".
          05 FILLER PIC X(30) VALUE "torsion_thin_wall_open_approx".
          05 FILLER PIC X(30) VALUE "shift".
          05 FILLER PIC X(30) VALUE "rotate".
          05 FILLER PIC X(30) VALUE "principal".
          05 FILLER PIC X(30) VALUE "fem_torsion_constant".
          05 FILLER PIC X(30) VALUE "fem_warping_constant".
          05 FILLER PIC X(30) VALUE "fem_shear_centre".
          05 FILLER PIC X(30) VALUE "fem_shear_areas_pilkey".
          05 FILLER PIC X(30) VALUE "fem_shear_areas_cowper".
       01 ITEM-TAB REDEFINES ITEM-NAMES.
          05 ITEM-NAME           PIC X(30) OCCURS 37 TIMES.
       01 SEEN-TAB.
          05 SEEN OCCURS 37 TIMES.
             10 SEEN-KIND        PIC 9 VALUE 0 OCCURS 2 TIMES.
       COPY "rm-detail.cpy".
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT W-PATH FROM ENVIRONMENT "RICEMATH_SECTIONS_RESULTS"
           OPEN INPUT REC-FILE
           IF W-FS NOT = "00"
               DISPLAY "replay: cannot open the results file " W-FS
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL W-FS NOT = "00"
               MOVE SPACES TO REC-LINE
               READ REC-FILE
                   AT END CONTINUE
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE REC-FILE
           IF W-END NOT = W-ROWS
               DISPLAY "replay: END count is missing or differs"
               ADD 1 TO W-FAILS
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 37
               IF SEEN-KIND(I, 1) = 0 OR SEEN-KIND(I, 2) = 0
                   DISPLAY "replay: no record for " ITEM-NAME(I)
                   ADD 1 TO W-FAILS
               END-IF
           END-PERFORM
           MOVE W-ROWS TO W-ROWS-EDIT
           DISPLAY "replay: rows " W-ROWS-EDIT
           MOVE W-FAILS TO W-ROWS-EDIT
           DISPLAY "replay: differences " W-ROWS-EDIT
           IF W-FAILS = 0
               MOVE 0 TO RETURN-CODE
           ELSE
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-LINE.
           IF REC-LINE(1:4) = "END "
               MOVE REC-LINE(5:12) TO W-END-TEXT
               COMPUTE W-END = FUNCTION NUMVAL(W-END-TEXT)
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO W-ARGS W-RESULTS W-NAME
           UNSTRING REC-LINE DELIMITED BY X"09"
               INTO W-TAG W-KIND W-ITEM W-CASE W-ARGS W-STATUS-TEXT
                    W-RESULTS W-NAME
           END-UNSTRING
           ADD 1 TO W-ROWS
           COMPUTE W-WANT-STATUS = FUNCTION NUMVAL(W-STATUS-TEXT)
           PERFORM VARYING I FROM 1 BY 1
                   UNTIL I > 37 OR ITEM-NAME(I) = W-ITEM
               CONTINUE
           END-PERFORM
           IF I > 37
               DISPLAY "replay: unknown item " FUNCTION TRIM(W-ITEM)
               ADD 1 TO W-FAILS
               EXIT PARAGRAPH
           END-IF
           IF W-KIND = "f64"
               MOVE 1 TO SEEN-KIND(I, 1)
           ELSE
               MOVE 1 TO SEEN-KIND(I, 2)
           END-IF
           PERFORM LOAD-ARGS
           MOVE LOW-VALUES TO OUT-AREA
           MOVE -1 TO ST
           IF W-KIND = "f64"
               PERFORM CALL-F64
           ELSE
               PERFORM CALL-F32
           END-IF
           PERFORM CHECK-ROW.

       LOAD-ARGS.
           MOVE 0 TO W-NARGS
           IF W-ARGS(1:1) NOT = "-"
               MOVE 1 TO P
               PERFORM UNTIL W-ARGS(P:1) = SPACE
                   MOVE W-ARGS(P:16) TO W-HEX
                   PERFORM HEX-TO-U64
                   ADD 1 TO W-NARGS
                   MOVE W-U64 TO A-U(W-NARGS)
                   PERFORM TO-F32
                   MOVE W-U32 TO F-U(W-NARGS)
                   MOVE W-U32 TO V-U(W-NARGS)
                   ADD 17 TO P
               END-PERFORM
           END-IF.

       HEX-TO-U64.
           MOVE 0 TO W-U64
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 16
               IF W-HEX(J:1) >= "a"
                   COMPUTE D = FUNCTION ORD(W-HEX(J:1))
                       - FUNCTION ORD("a") + 10
               ELSE
                   COMPUTE D = FUNCTION ORD(W-HEX(J:1)) - FUNCTION ORD("0")
               END-IF
               COMPUTE W-U64 = W-U64 * 16 + D
           END-PERFORM.

      *> Bits of the float with the value of the double in W-U64, computed
      *> with whole numbers so that no rounding can happen.
       TO-F32.
           DIVIDE W-U64 BY 9223372036854775808 GIVING W-SIGN
               REMAINDER W-MANT
           DIVIDE W-MANT BY 4503599627370496 GIVING W-EXP
               REMAINDER W-MANT
           DIVIDE W-MANT BY 536870912 GIVING W-MANT
           EVALUATE TRUE
               WHEN W-EXP = 2047
                   MOVE 255 TO W-EXP
               WHEN W-EXP > 896
                   SUBTRACT 896 FROM W-EXP
               WHEN OTHER
                   MOVE 0 TO W-EXP
                   MOVE 0 TO W-MANT
           END-EVALUATE
           COMPUTE W-U32 = W-SIGN * 2147483648 + W-EXP * 8388608 + W-MANT.

       CHECK-ROW.
           MOVE 0 TO W-KINDCODE
           IF ST NOT = 0
               COMPUTE W-KINDCODE = FUNCTION MOD(ST, 256)
           END-IF
           IF W-KINDCODE NOT = W-WANT-STATUS
               PERFORM REPORT-ROW
               EXIT PARAGRAPH
           END-IF
           IF ST NOT = 0
               IF RM-DETAIL-CODE NOT = ST
                   PERFORM REPORT-ROW
               END-IF
               IF W-WANT-STATUS = 1
                   MOVE 0 TO W-LEN
                   INSPECT RM-DETAIL-FIELD TALLYING W-LEN
                       FOR CHARACTERS BEFORE INITIAL X"00"
                   IF RM-DETAIL-FIELD(1:W-LEN) NOT = FUNCTION TRIM(W-NAME)
                       PERFORM REPORT-ROW
                   END-IF
               END-IF
               EXIT PARAGRAPH
           END-IF
           MOVE 0 TO W-NWANT
           MOVE 1 TO P
           PERFORM UNTIL W-RESULTS(P:1) = SPACE OR W-RESULTS(P:1) = "-"
               MOVE W-RESULTS(P:16) TO W-HEX
               PERFORM HEX-TO-U64
               ADD 1 TO W-NWANT
               ADD 17 TO P
               IF W-KIND = "f64"
                   IF O-U(W-NWANT) NOT = W-U64
      *>               any NaN matches a NaN
                       IF FUNCTION MOD(W-U64, 9223372036854775808)
                              <= 9218868437227405312
                          OR FUNCTION MOD(O-U(W-NWANT), 9223372036854775808)
                              <= 9218868437227405312
                           PERFORM REPORT-ROW
                       END-IF
                   END-IF
               ELSE
                   PERFORM TO-F32
                   IF O-F(W-NWANT) NOT = W-U32
                       IF FUNCTION MOD(W-U32, 2147483648) <= 2139095040
                          OR FUNCTION MOD(O-F(W-NWANT), 2147483648)
                              <= 2139095040
                           PERFORM REPORT-ROW
                       END-IF
                   END-IF
               END-IF
           END-PERFORM
           IF W-NWANT NOT = W-NOUT
               PERFORM REPORT-ROW
           END-IF.

       REPORT-ROW.
           ADD 1 TO W-FAILS
           IF W-FAILS <= 10
               DISPLAY "replay: differs: " W-KIND " " FUNCTION TRIM(W-ITEM)
                   " " FUNCTION TRIM(W-CASE) " status " ST
           END-IF.

       CALL-F64.
           MOVE 24 TO W-NOUT
           EVALUATE W-ITEM
           WHEN "rectangle"
               CALL "rm_sections_rectangle" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circle"
               CALL "rm_sections_circle" USING BY VALUE A(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_circle"
               CALL "rm_sections_hollow_circle" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_rectangle"
               CALL "rm_sections_hollow_rectangle" USING BY VALUE A(1) A(2)
                   A(3) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "ellipse"
               CALL "rm_sections_ellipse" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_ellipse"
               CALL "rm_sections_hollow_ellipse" USING BY VALUE A(1) A(2)
                   A(3) A(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "triangle"
               CALL "rm_sections_triangle" USING BY VALUE A(1) A(2) A(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "trapezoid"
               CALL "rm_sections_trapezoid" USING BY VALUE A(1) A(2) A(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "regular_polygon"
               MOVE A(1) TO N-SIDES
               CALL "rm_sections_regular_polygon" USING
                   BY VALUE UNSIGNED SIZE IS AUTO N-SIDES BY VALUE A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circular_sector"
               CALL "rm_sections_circular_sector" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circular_segment"
               CALL "rm_sections_circular_segment" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "semicircle"
               CALL "rm_sections_semicircle" USING BY VALUE A(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "i_shape"
               CALL "rm_sections_i_shape" USING BY VALUE A(1) A(2) A(3) A(4)
                   A(5) A(6) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "i_shape_symmetric"
               CALL "rm_sections_i_shape_symmetric" USING BY VALUE A(1) A(2)
                   A(3) A(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "channel"
               CALL "rm_sections_channel" USING BY VALUE A(1) A(2) A(3) A(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "tee"
               CALL "rm_sections_tee" USING BY VALUE A(1) A(2) A(3) A(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "angle"
               CALL "rm_sections_angle" USING BY VALUE A(1) A(2) A(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "angle_equal"
               CALL "rm_sections_angle_equal" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "z_shape"
               CALL "rm_sections_z_shape" USING BY VALUE A(1) A(2) A(3) A(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "polygon"
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_polygon" USING BY REFERENCE A-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "polygon_plastic"
               MOVE 4 TO W-NOUT
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_polygon_plastic" USING BY REFERENCE A-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "composite"
               COMPUTE N-COUNT = W-NARGS / 11
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-COUNT
                   MOVE A((K - 1) * 11 + 1) TO PT-SHAPE(K)
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > 10
                       MOVE A-U((K - 1) * 11 + 1 + J) TO PT-U(K, J)
                   END-PERFORM
               END-PERFORM
               CALL "rm_sections_composite" USING BY REFERENCE PART-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_circle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_circle" USING BY VALUE A(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_hollow_circle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_hollow_circle" USING
                   BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_ellipse"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_ellipse" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_equilateral_triangle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_equilateral_triangle" USING
                   BY VALUE A(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_rectangle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_rectangle" USING BY VALUE A(1) A(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_thin_wall_closed"
               MOVE 1 TO W-NOUT
               COMPUTE N-COUNT = (W-NARGS - 1) / 2
               CALL "rm_sections_torsion_thin_wall_closed" USING
                   BY VALUE A(1) BY REFERENCE A(2)
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_thin_wall_open_approx"
               MOVE 1 TO W-NOUT
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_torsion_thin_wall_open_approx" USING
                   BY REFERENCE A-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "shift"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_shift" USING BY VALUE A(1) A(2) A(3) A(4)
                   A(5) A(6) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "rotate"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_rotate" USING BY VALUE A(1) A(2) A(3) A(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "principal"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_principal" USING BY VALUE A(1) A(2) A(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN OTHER
               PERFORM FEM-F64
           END-EVALUATE.

      *> FEM args: node count, node pairs, triangle indices, then (shear
      *> areas only) Poisson's ratio.
       FEM-LAYOUT.
           MOVE A(1) TO N-COUNT
           COMPUTE K = 1 + 2 * N-COUNT
           COMPUTE N-TRI = (W-NARGS - K) / 3
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3 * N-TRI
               MOVE A(K + J) TO TRI(J)
           END-PERFORM.

       FEM-F64.
           PERFORM FEM-LAYOUT
           EVALUATE W-ITEM
           WHEN "fem_torsion_constant"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_fem_torsion_constant" USING
                   BY REFERENCE A(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_warping_constant"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_fem_warping_constant" USING
                   BY REFERENCE A(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_centre"
               MOVE 2 TO W-NOUT
               CALL "rm_sections_fem_shear_centre" USING
                   BY REFERENCE A(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_areas_pilkey"
               MOVE 4 TO W-NOUT
               CALL "rm_sections_fem_shear_areas_pilkey" USING
                   BY REFERENCE A(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY VALUE A(W-NARGS)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_areas_cowper"
               MOVE 4 TO W-NOUT
               CALL "rm_sections_fem_shear_areas_cowper" USING
                   BY REFERENCE A(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY VALUE A(W-NARGS)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           END-EVALUATE.

       CALL-F32.
           MOVE 24 TO W-NOUT
           EVALUATE W-ITEM
           WHEN "rectangle"
               CALL "rm_sections_rectangle_f32" USING BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circle"
               CALL "rm_sections_circle_f32" USING BY VALUE F(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_circle"
               CALL "rm_sections_hollow_circle_f32" USING BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_rectangle"
               CALL "rm_sections_hollow_rectangle_f32" USING BY VALUE F(1)
                   F(2) F(3) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "ellipse"
               CALL "rm_sections_ellipse_f32" USING BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "hollow_ellipse"
               CALL "rm_sections_hollow_ellipse_f32" USING BY VALUE F(1) F(2)
                   F(3) F(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "triangle"
               CALL "rm_sections_triangle_f32" USING BY VALUE F(1) F(2) F(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "trapezoid"
               CALL "rm_sections_trapezoid_f32" USING BY VALUE F(1) F(2) F(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "regular_polygon"
               MOVE A(1) TO N-SIDES
               CALL "rm_sections_regular_polygon_f32" USING
                   BY VALUE UNSIGNED SIZE IS AUTO N-SIDES BY VALUE F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circular_sector"
               CALL "rm_sections_circular_sector_f32" USING BY VALUE F(1)
                   F(2) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "circular_segment"
               CALL "rm_sections_circular_segment_f32" USING BY VALUE F(1)
                   F(2) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "semicircle"
               CALL "rm_sections_semicircle_f32" USING BY VALUE F(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "i_shape"
               CALL "rm_sections_i_shape_f32" USING BY VALUE F(1) F(2) F(3)
                   F(4) F(5) F(6)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "i_shape_symmetric"
               CALL "rm_sections_i_shape_symmetric_f32" USING BY VALUE F(1)
                   F(2) F(3) F(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "channel"
               CALL "rm_sections_channel_f32" USING BY VALUE F(1) F(2) F(3)
                   F(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "tee"
               CALL "rm_sections_tee_f32" USING BY VALUE F(1) F(2) F(3) F(4)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "angle"
               CALL "rm_sections_angle_f32" USING BY VALUE F(1) F(2) F(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "angle_equal"
               CALL "rm_sections_angle_equal_f32" USING BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "z_shape"
               CALL "rm_sections_z_shape_f32" USING BY VALUE F(1) F(2) F(3)
                   F(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "polygon"
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_polygon_f32" USING BY REFERENCE F-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "polygon_plastic"
               MOVE 4 TO W-NOUT
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_polygon_plastic_f32" USING
                   BY REFERENCE F-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "composite"
               COMPUTE N-COUNT = W-NARGS / 11
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-COUNT
                   MOVE A((K - 1) * 11 + 1) TO PF-SHAPE(K)
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > 10
                       MOVE F-U((K - 1) * 11 + 1 + J) TO PF-U(K, J)
                   END-PERFORM
               END-PERFORM
               CALL "rm_sections_composite_f32" USING BY REFERENCE PARTF-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_circle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_circle_f32" USING BY VALUE F(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_hollow_circle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_hollow_circle_f32" USING
                   BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_ellipse"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_ellipse_f32" USING
                   BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_equilateral_triangle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_equilateral_triangle_f32" USING
                   BY VALUE F(1)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_rectangle"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_torsion_rectangle_f32" USING
                   BY VALUE F(1) F(2)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_thin_wall_closed"
               MOVE 1 TO W-NOUT
               COMPUTE N-COUNT = (W-NARGS - 1) / 2
               CALL "rm_sections_torsion_thin_wall_closed_f32" USING
                   BY VALUE F(1) BY REFERENCE FS(2)
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "torsion_thin_wall_open_approx"
               MOVE 1 TO W-NOUT
               COMPUTE N-COUNT = W-NARGS / 2
               CALL "rm_sections_torsion_thin_wall_open_approx_f32" USING
                   BY REFERENCE F-TAB
                   BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "shift"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_shift_f32" USING BY VALUE F(1) F(2) F(3)
                   F(4) F(5) F(6)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "rotate"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_rotate_f32" USING BY VALUE F(1) F(2) F(3)
                   F(4) BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "principal"
               MOVE 3 TO W-NOUT
               CALL "rm_sections_principal_f32" USING BY VALUE F(1) F(2) F(3)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN OTHER
               PERFORM FEM-F32
           END-EVALUATE.

       FEM-F32.
           PERFORM FEM-LAYOUT
           EVALUATE W-ITEM
           WHEN "fem_torsion_constant"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_fem_torsion_constant_f32" USING
                   BY REFERENCE FS(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_warping_constant"
               MOVE 1 TO W-NOUT
               CALL "rm_sections_fem_warping_constant_f32" USING
                   BY REFERENCE FS(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_centre"
               MOVE 2 TO W-NOUT
               CALL "rm_sections_fem_shear_centre_f32" USING
                   BY REFERENCE FS(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_areas_pilkey"
               MOVE 4 TO W-NOUT
               CALL "rm_sections_fem_shear_areas_pilkey_f32" USING
                   BY REFERENCE FS(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY VALUE F(W-NARGS)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           WHEN "fem_shear_areas_cowper"
               MOVE 4 TO W-NOUT
               CALL "rm_sections_fem_shear_areas_cowper_f32" USING
                   BY REFERENCE FS(2) BY VALUE UNSIGNED SIZE IS AUTO N-COUNT
                   BY REFERENCE TRI-TAB BY VALUE UNSIGNED SIZE IS AUTO N-TRI
                   BY VALUE F(W-NARGS)
                   BY REFERENCE OUT-AREA RM-DETAIL RETURNING ST
           END-EVALUATE.
