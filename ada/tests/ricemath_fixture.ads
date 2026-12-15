--  Test code: the reader for the .tsv files of tests/fixtures/, and the replay comparison.

with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;

package Ricemath_Fixture
  with
    SPARK_Mode => Off  --  Fixture comparisons use floating point arithmetic.
is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   --  A bad row: the message names the file and the line.
   Fixture_Error : exception;

   --  One fixture file: the column names and the rows (lines of tab-separated fields).
   type Table is record
      Path    : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Line_Vectors.Vector;
      Rows    : Line_Vectors.Vector;
   end record;

   --  Read a file. Lines that start with '#' are skipped. The first other line holds the
   --  column names. A row with another field count raises Fixture_Error.
   function Read (Path : String) return Table;

   function Row_Count (T : Table) return Natural;

   --  The field of a row (Row and Column count from 1).
   function Field (T : Table; Row, Column : Positive) return String;

   --  The index of a column name, or 0.
   function Column (T : Table; Name : String) return Natural;

   function Field_Name (T : Table; Index : Positive) return String;

   --  Replay one output using the tolerance and scales of its fixture row.
   --  Eps is the machine epsilon of the result type. Present marks an option.
   function Matches
     (T        : Table;
      Row      : Positive;
      Name     : String;
      Got, Eps : Long_Float;
      Present  : Boolean := True) return Boolean;

   --  A field as a number. "nan", "inf", "-inf" and "infinity" are accepted in any case.
   --  Present is False for "-" and "*" (no value, any value).
   procedure Parse
     (Item : String; Value : out Long_Float; Present : out Boolean);

   --  The comparison of tests/common/: equal values, or an error of at most
   --  K * Eps * Scale. NaN equals NaN. A NaN against a number is not within.
   function Within (Got, Want, K, Eps, Scale : Long_Float) return Boolean;
end Ricemath_Fixture;
