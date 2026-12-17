      *> Input that the library rejects gives a status; the program goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. errors.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-constants.cpy".
       COPY "rm-detail.cpy".
       COPY "rm-section.cpy".
       01 ST          BINARY-LONG SIGNED.
       01 KIND-CODE   BINARY-LONG SIGNED.
       01 POSITION-0  BINARY-LONG SIGNED.
       01 W-WIDTH     COMP-2 VALUE -1.
       01 W-HEIGHT    COMP-2 VALUE 2.
       01 NAME-PTR    USAGE POINTER.
       01 W-TEXT      PIC X(64).
       01 W-FAILS     BINARY-LONG VALUE 0.
       LINKAGE SECTION.
       01 C-TEXT      PIC X(64).
       PROCEDURE DIVISION.
           MOVE 7 TO RM-AREA
           CALL "rm_sections_rectangle" USING BY VALUE W-WIDTH W-HEIGHT
               BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST
           CALL "rm_sections_error_kind" USING BY VALUE ST
               RETURNING KIND-CODE
           COMPUTE POSITION-0 = ST / 256 - 1
           IF KIND-CODE NOT = RM-INVALID-INPUT OR POSITION-0 NOT = 0
               OR RM-DETAIL-CODE NOT = ST OR RM-AREA NOT = 7
               OR RM-DETAIL-FIELD(1:6) NOT = "width" & X"00"
               DISPLAY "errors: invalid width: " ST
               ADD 1 TO W-FAILS
           END-IF
           CALL "rm_sections_error_kind_name" USING BY VALUE ST
               RETURNING NAME-PTR
           PERFORM READ-TEXT
           IF W-TEXT NOT = "invalid_input"
               DISPLAY "errors: kind name " W-TEXT
               ADD 1 TO W-FAILS
           END-IF
           CALL "rm_sections_status_name" USING BY VALUE KIND-CODE
               RETURNING NAME-PTR
           PERFORM READ-TEXT
           IF W-TEXT NOT = "invalid_input"
               DISPLAY "errors: status name " W-TEXT
               ADD 1 TO W-FAILS
           END-IF
      *>   A null detail pointer is allowed; a null output is a status.
           CALL "rm_sections_rectangle" USING BY VALUE W-WIDTH W-HEIGHT
               BY REFERENCE OMITTED OMITTED RETURNING ST
           IF FUNCTION MOD(ST, 256) NOT = RM-NULL-POINTER
               DISPLAY "errors: null output: " ST
               ADD 1 TO W-FAILS
           END-IF
           CALL "rm_sections_version" RETURNING NAME-PTR
           PERFORM READ-TEXT
           IF W-TEXT = SPACES
               DISPLAY "errors: no version"
               ADD 1 TO W-FAILS
           END-IF
           IF W-FAILS = 0
               DISPLAY "errors: ok"
               MOVE 0 TO RETURN-CODE
           ELSE
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       READ-TEXT.
           SET ADDRESS OF C-TEXT TO NAME-PTR
           MOVE SPACES TO W-TEXT
           UNSTRING C-TEXT DELIMITED BY X"00" INTO W-TEXT
           END-UNSTRING.
