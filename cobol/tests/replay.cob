       IDENTIFICATION DIVISION.
       PROGRAM-ID. probe.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W            COMP-1 VALUE 2.
       01 H            COMP-1 VALUE 3.
       01 OUT-REC.
          05 V         COMP-1 OCCURS 24 TIMES.
       01 ST           BINARY-LONG SIGNED.
       PROCEDURE DIVISION.
           CALL STATIC "rm_sections_rectangle_f32"
               USING BY VALUE W H BY REFERENCE OUT-REC
                     BY VALUE 0 SIZE IS 8
               RETURNING ST
           END-CALL
           DISPLAY ST " " V(1)
           STOP RUN.
