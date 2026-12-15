with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with Ricemath_Suite;

--  The gate runs this program from the repository root.
procedure Test_Main is
   function Runner is new AUnit.Run.Test_Runner_With_Status
     (Ricemath_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Runner (Reporter);
   use type AUnit.Status;
begin
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
