with AUnit.Test_Cases;
with AUnit;
package Polygon_Tests with
   SPARK_Mode => Off  --  Tests compare floating point geometry.
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Polygon_Tests;
