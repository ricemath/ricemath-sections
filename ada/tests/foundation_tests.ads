with AUnit.Test_Cases;
with AUnit;

package Foundation_Tests
  with SPARK_Mode => On
is
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (Item : in out Test);
   overriding
   function Name (Item : Test) return AUnit.Message_String;
end Foundation_Tests;
