with AUnit;
with AUnit.Test_Cases;
--  Coverage test: every function of capi/include/ricemath_sections.h is in the Ada sources.
package Ricemath_Header_Coverage_Tests with SPARK_Mode => Off is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Ricemath_Header_Coverage_Tests;
