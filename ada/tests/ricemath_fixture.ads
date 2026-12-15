with Ada.Containers.Indefinite_Vectors;

--  Test-only TSV reader and replay with tests/common/ tolerance rules.
package Ricemath_Fixture with
   SPARK_Mode => Off  --  Fixture comparisons use floating point arithmetic.
is
   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   Fixture_Error : exception; --  Bad rows name their file and line.
   type Table is record
      Columns, Rows : Line_Vectors.Vector;
   end record;
   function Read (Path : String) return Table;
   function Row_Count (T : Table) return Natural;
   function Field (T : Table; Row, Column : Positive) return String;
   function Column (T : Table; Name : String) return Natural;
   function Field_Name (T : Table; Index : Positive) return String;
   function Matches
     (T : Table; Row : Positive; Name : String; Got, Eps : Long_Float;
      Present : Boolean := True) return Boolean;
   --  Case-insensitive NaN/infinities; '-' and '*' have Present = False.
   procedure Parse (Item : String; Value : out Long_Float; Present : out Boolean);
   function Within (Got, Want, K, Eps, Scale : Long_Float) return Boolean;
end Ricemath_Fixture;
