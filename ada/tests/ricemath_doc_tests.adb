with Ada.Containers;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fixture;
with Sections_Example;
package body Ricemath_Doc_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   use Ricemath_Fixture.Line_Vectors;
   use Ada.Strings.Fixed;
   function Lines (Path : String) return Vector is
      F : Ada.Text_IO.File_Type;
      V : Vector;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         V.Append (Ada.Text_IO.Get_Line (F));
      end loop;
      Ada.Text_IO.Close (F);
      return V;
   end Lines;
   function Block (V : Vector; Marker : String) return Vector is
      R : Vector;
      Active : Boolean := False;
   begin
      for S of V loop
         if Active then
            exit when S = "```";
            R.Append (S);
         elsif S = Marker then
            Active := True;
         end if;
      end loop;
      Assert (Active and then not R.Is_Empty, "missing block " & Marker);
      return R;
   end Block;
   procedure Equal (Got, Want : Vector; Label_Text : String) is
   begin
      Assert (Got.Length = Want.Length, Label_Text & " line count");
      for I in Want.First_Index .. Want.Last_Index loop
         Assert (Got.Element (I) = Want.Element (I), Label_Text & " line" & I'Image &
                 ": expected " & Want.Element (I) & ", got " & Got.Element (I));
      end loop;
   end Equal;
   --  Given the documented program, when run, then code and output match.
   procedure Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Vector := Lines ("docs/ada.md");
      F : Ada.Text_IO.File_Type;
   begin
      Equal (Lines ("ada/examples/sections_example.adb"),
             Block (Doc, "```ada"), "example source");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, "target/ada-example.txt");
      Ada.Text_IO.Set_Output (F);
      Sections_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (F);
      Equal (Lines ("target/ada-example.txt"), Block (Doc, "```text"),
             "example output");
   exception
      when others =>
         Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
         if Ada.Text_IO.Is_Open (F) then Ada.Text_IO.Close (F); end if;
         raise;
   end Example;
   --  Given public declarations, when checked, then each has a full section.
   procedure Coverage (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Vector := Lines ("docs/ada.md");
      Search : Ada.Directories.Search_Type;
      Entry_Info : Ada.Directories.Directory_Entry_Type;
      Count : Natural := 0;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Info);
         for S of Lines (Ada.Directories.Full_Name (Entry_Info)) loop
            declare
               P : constant Natural := Index (S, "function ");
            begin
               if P > 0 and then Index (Trim (S, Ada.Strings.Both), "function ") = 1 then
                  declare
                     Tail : constant String := Trim (S (P + 9 .. S'Last), Ada.Strings.Both);
                     Stop : constant Natural := (if Index (Tail, " ") = 0
                       then Tail'Last + 1 else Index (Tail, " "));
                     Heading : constant String := "### " & Tail (Tail'First .. Stop - 1);
                     Body_Text : Vector;
                     Found : Boolean := False;
                  begin
                     for D of Doc loop
                        exit when Found and then Index (D, "#") = 1;
                        if Found then Body_Text.Append (D); end if;
                        if D = Heading then Found := True; end if;
                     end loop;
                     Assert (Found, "undocumented " & Heading);
                     Assert (Body_Text.Length >= 1, "empty " & Heading);
                     declare
                        B : constant String := Body_Text.First_Element;
                     begin
                        Assert (Index (B, "**Call:**") > 0 and then
                          Index (B, "**Units:**") > 0 and then
                          Index (B, "**Errors:**") > 0 and then
                          Index (B, "**Example:**") > 0, "incomplete " & Heading);
                     end;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count > 20, "public declaration scan");
   end Coverage;
   --  Given Alire metadata, when read, then the index fields are present.
   procedure Metadata (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : constant Vector := Lines ("ada/alire.toml");
      function Has (S : String) return Boolean is
      begin
         for L of V loop
            if Index (L, S) = 1 then return True; end if;
         end loop;
         return False;
      end Has;
   begin
      for L of V loop
         if Index (L, "description = ") = 1 then
            Assert (L'Length - 16 <= 72, "Alire description length");
         end if;
      end loop;
      Assert (Has ("description = ") and then Has ("long-description = ")
        and then Has ("website = ""https://ricemath.com/sections""")
        and then Has ("authors = [""Kevin J. Rice""]")
        and then Has ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]")
        and then Has ("maintainers-logins = [""justanyone""]")
        and then Has ("licenses = ""MIT OR Apache-2.0""")
        and then Has ("tags = ["), "Alire index fields");
   end Metadata;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Example'Access, "document code and output");
      Register_Routine (T, Coverage'Access, "public Ada function coverage");
      Register_Routine (T, Metadata'Access, "Alire index fields");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada user page");
   end Name;
end Ricemath_Doc_Tests;
