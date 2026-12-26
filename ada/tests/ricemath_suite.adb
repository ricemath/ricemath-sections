with Ricemath_Formed_Tests;
with Ricemath_Header_Coverage_Tests;
with Ricemath_Doc_Tests;
with Ricemath_Shape_Tests;
with Ricemath_Tests;
with Ricemath_Torsion_Tests;

package body Ricemath_Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Ricemath_Tests.Test_Case;
   Case_2 : aliased Ricemath_Torsion_Tests.Test_Case;

   Case_3 : aliased Ricemath_Doc_Tests.Test_Case;

   Case_4 : aliased Ricemath_Formed_Tests.Test_Case;
   Case_5 : aliased Ricemath_Header_Coverage_Tests.Test_Case;
   Case_6 : aliased Ricemath_Shape_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Case_1'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_2'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_3'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_4'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_5'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_6'Access);
      return Result'Access;
   end Suite;
end Ricemath_Suite;
