      *> rm_sections_error_detail (208 bytes). Text ends at the first X"00".
       01 RM-DETAIL.
          05 RM-DETAIL-CODE           BINARY-LONG SIGNED.
          05 RM-DETAIL-SET            BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED-COUNT BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND-COUNT    BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-AT-INDEX       BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-NUMBER COMP-2.
          05 RM-DETAIL-FOUND-NUMBER   COMP-2.
          05 RM-DETAIL-FIELD          PIC X(32).
          05 RM-DETAIL-REASON         PIC X(128).
