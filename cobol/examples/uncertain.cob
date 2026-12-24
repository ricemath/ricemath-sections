      *> A plain call and an uncertain call of torsion_rectangle, and how to read the note.
      *> The program checks itself and shows "uncertain: ok".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. uncertain.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-constants.cpy".
       COPY "rm-detail.cpy".
       COPY "rm-uncertain.cpy".
       01 ST            BINARY-LONG SIGNED.
       01 W-WIDTH       COMP-2 VALUE 6.
       01 W-HEIGHT      COMP-2 VALUE 4.
       01 W-J           COMP-2.
       01 W-FAILS       BINARY-LONG VALUE 0.
       01 W-TEXT        PIC X(64).
       LINKAGE SECTION.
       01 C-TEXT        PIC X(64).
       PROCEDURE DIVISION.
      *>   The plain call: no word about uncertainty.
           CALL "rm_sections_torsion_rectangle" USING BY VALUE W-WIDTH
               W-HEIGHT BY REFERENCE W-J RM-DETAIL RETURNING ST
           IF ST NOT = RM-OK
               DISPLAY "uncertain: plain call " ST
               ADD 1 TO W-FAILS
           END-IF
      *>   The uncertain call: one (value, std_dev) for each input.
           MOVE 6 TO RM-U-VALUE(1)
           MOVE 0.1 TO RM-U-STD-DEV(1)
           MOVE 4 TO RM-U-VALUE(2)
           MOVE 0.1 TO RM-U-STD-DEV(2)
           CALL "rm_sections_torsion_rectangle_propagate" USING
               BY REFERENCE RM-U-VALUE-U RM-U-STD-DEV-U OMITTED
               RM-U-OUT-VALUE-U RM-U-OUT-STD-DEV-U RM-U-NOTE-U RM-U-GRAD-U
               RM-DETAIL RETURNING ST
           IF ST NOT = RM-OK OR RM-U-OUT-VALUE(1) NOT = W-J
               OR RM-U-OUT-STD-DEV(1) NOT > 0 OR RM-U-NOTE(1) NOT = 0
               DISPLAY "uncertain: uncertain call " ST
               ADD 1 TO W-FAILS
           END-IF
      *>   Near a limit the result is complete, status is 0 and the note names the input.
           MOVE 0.9 TO RM-U-STD-DEV(1)
           MOVE 4 TO RM-U-STD-DEV(2)
           CALL "rm_sections_torsion_rectangle_propagate" USING
               BY REFERENCE RM-U-VALUE-U RM-U-STD-DEV-U OMITTED
               RM-U-OUT-VALUE-U RM-U-OUT-STD-DEV-U RM-U-NOTE-U RM-U-GRAD-U
               RM-DETAIL RETURNING ST
           COMPUTE RM-U-NOTE-KIND-U = FUNCTION MOD(RM-U-NOTE(1), 256)
           COMPUTE RM-U-NOTE-INPUT-U = RM-U-NOTE(1) / 256 - 1
           IF ST NOT = RM-OK OR RM-U-NOTE-KIND-U NOT = RM-NOTE-NEAR-LIMIT-U
               OR RM-U-NOTE-INPUT-U < 0
               DISPLAY "uncertain: near_limit " ST " " RM-U-NOTE(1)
               ADD 1 TO W-FAILS
           END-IF
           CALL "rm_sections_note_text" USING BY VALUE RM-U-NOTE(1)
               RETURNING RM-U-NOTE-PTR-U
           SET ADDRESS OF C-TEXT TO RM-U-NOTE-PTR-U
           MOVE C-TEXT TO W-TEXT
           IF W-TEXT = SPACES
               DISPLAY "uncertain: no note text"
               ADD 1 TO W-FAILS
           END-IF
      *>   A std_dev below 0 is an error that the status gives.
           MOVE -1 TO RM-U-STD-DEV(1)
           CALL "rm_sections_torsion_rectangle_propagate" USING
               BY REFERENCE RM-U-VALUE-U RM-U-STD-DEV-U OMITTED
               RM-U-OUT-VALUE-U RM-U-OUT-STD-DEV-U RM-U-NOTE-U RM-U-GRAD-U
               RM-DETAIL RETURNING ST
           IF FUNCTION MOD(ST, 256) NOT = RM-BAD-STD-DEV-U
               DISPLAY "uncertain: bad std_dev " ST
               ADD 1 TO W-FAILS
           END-IF
           IF W-FAILS = 0
               DISPLAY "uncertain: ok"
           ELSE
               DISPLAY "uncertain: FAILED " W-FAILS
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
