      *> A pipe with an outside diameter of 100 and a wall of 5.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. pipe.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-constants.cpy".
       COPY "rm-detail.cpy".
       COPY "rm-section.cpy".
       01 ST          BINARY-LONG SIGNED.
       01 DIAMETER    COMP-2 VALUE 100.
       01 WALL        COMP-2 VALUE 5.
       01 SHOWN       PIC Z(8)9.999.
       PROCEDURE DIVISION.
           CALL "rm_sections_hollow_circle" USING BY VALUE DIAMETER WALL
               BY REFERENCE RM-SECTION RM-DETAIL RETURNING ST
           IF ST NOT = RM-OK
               DISPLAY "error " ST
               STOP RUN RETURNING 1
           END-IF
           MOVE RM-AREA TO SHOWN
           DISPLAY "area      " FUNCTION TRIM(SHOWN)
           MOVE RM-IXX TO SHOWN
           DISPLAY "ixx       " FUNCTION TRIM(SHOWN)
           MOVE RM-ZX-TOP TO SHOWN
           DISPLAY "modulus   " FUNCTION TRIM(SHOWN)
           STOP RUN.
