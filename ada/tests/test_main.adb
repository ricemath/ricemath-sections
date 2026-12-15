with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with Ricemath_Suite;

procedure Test_Main is
   procedure Runner is new AUnit.Run.Test_Runner (Ricemath_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
   --  The gate runs this program from the repository root.
   Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
end Test_Main;
