with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Unbounded;
with AUnit.Assertions;

--  Reads the C header and the Ada sources from the repository root (the gate runs from there).
--  Names without the prefix and the _f32 suffix. A name in Exceptions is allowed with its reason.
--  The 13 shape constructors are pending: the task SECTIONS-SHAPE-FUNCTIONS-IN-ADA-EXCEL-XLL adds them and empties Pending.
package body Ricemath_Header_Coverage_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   --  Exceptions: the names that Ada does not offer as a function (each with its reason, in Skip below).
   --  Pending: the 13 shape constructors; the task SECTIONS-SHAPE-FUNCTIONS-IN-ADA-EXCEL-XLL adds them and empties this list.

   function Read_File (Path : String) return String is
      use Ada.Text_IO;
      F    : File_Type;
      Text : Unbounded_String;
   begin
      Open (F, In_File, Path);
      while not End_Of_File (F) loop
         Append (Text, Get_Line (F) & ASCII.LF);
      end loop;
      Close (F);
      return To_String (Text);
   end Read_File;

   --  Lower-case text with the contents of all Ada specifications of ada/src.
   function Ada_Sources return String is
      use Ada.Directories;
      Search  : Search_Type;
      Entry_E : Directory_Entry_Type;
      Text    : Unbounded_String;
   begin
      Start_Search (Search, "ada/src", "*.ads");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_E);
         Append (Text, Read_File (Full_Name (Entry_E)));
      end loop;
      End_Search (Search);
      return Ada.Characters.Handling.To_Lower (To_String (Text));
   end Ada_Sources;

   --  The Ada identifier of a snake-case name is the same word with case folded.
   function Mentioned (Sources : String; Name : String) return Boolean is
      use Ada.Strings.Fixed;
      Key : constant String := Ada.Characters.Handling.To_Lower (Name);
      From : Natural := Sources'First;
      Pos  : Natural;
   begin
      loop
         Pos := Index (Sources (From .. Sources'Last), Key);
         exit when Pos = 0;
         declare
            Before_OK : constant Boolean := Pos = Sources'First
              or else not (Ada.Characters.Handling.Is_Alphanumeric (Sources (Pos - 1))
                           or else Sources (Pos - 1) = '_');
            After : constant Natural := Pos + Key'Length;
            After_OK : constant Boolean := After > Sources'Last
              or else not (Ada.Characters.Handling.Is_Alphanumeric (Sources (After))
                           or else Sources (After) = '_');
         begin
            if Before_OK and then After_OK then
               return True;
            end if;
         end;
         From := Pos + 1;
         exit when From > Sources'Last;
      end loop;
      return False;
   end Mentioned;

   --  The Ada identifier of a C name where Ada spells it in another way (checked in ada/src).
   function Ada_Name (C : String) return String is
   begin
      if C = "fem_torsion_constant" then
         return "torsion_constant_fem";
      elsif C = "fem_warping_constant" then
         return "warping_constant_fem";
      elsif C = "fem_shear_areas_pilkey" then
         return "shear_areas_pilkey";
      elsif C = "fem_shear_areas_cowper" then
         return "shear_areas_cowper";
      elsif C = "fem_shear_centre" then
         return "shear_centre_trefftz";
      elsif C = "i_shape_symmetric_filleted" then
         return "ishape_symmetric_filleted";
      elsif C = "i_shape_symmetric_tapered" then
         return "ishape_symmetric_tapered";
      else
         return C;
      end if;
   end Ada_Name;

   procedure Header_Names_Are_In_Ada (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Header  : constant String := Read_File ("capi/include/ricemath_sections.h");
      Sources : constant String := Ada_Sources;
      Marker  : constant String := "rm_sections_";
      Missing : Natural := 0;
      From    : Natural := Header'First;
      Pos     : Natural;
   begin
      loop
         Pos := Ada.Strings.Fixed.Index (Header (From .. Header'Last), Marker);
         exit when Pos = 0;
         declare
            Start : constant Positive := Pos + Marker'Length;
            Stop  : Natural := Start;
         begin
            while Stop <= Header'Last and then
              (Ada.Characters.Handling.Is_Lower (Header (Stop))
               or else Header (Stop) in '0' .. '9' or else Header (Stop) = '_')
            loop
               Stop := Stop + 1;
            end loop;
            if Stop <= Header'Last and then Header (Stop) = '(' then
               declare
                  Full : constant String := Header (Start .. Stop - 1);
                  Name : constant String :=
                    (if Full'Length > 4 and then Full (Full'Last - 3 .. Full'Last) = "_f32"
                     then Full (Full'First .. Full'Last - 4) else Full);
                  Skip : constant Boolean :=
                    Name = "version" or else Name = "error_kind"
                    or else Name = "error_kind_name" or else Name = "status_name"
                    or else Name = "angle" or else Name = "channel" or else Name = "circle"
                    or else Name = "composite" or else Name = "ellipse"
                    or else Name = "hollow_circle" or else Name = "hollow_ellipse"
                    or else Name = "i_shape_symmetric" or else Name = "rectangle"
                    or else Name = "regular_polygon" or else Name = "trapezoid"
                    or else Name = "triangle" or else Name = "z_shape"
                    --  Pending: the 6 plain shape functions; the task SECTIONS-SHAPE-FUNCTIONS-IN-ADA-EXCEL-XLL writes them.
                    or else Name = "circular_sector" or else Name = "circular_segment"
                    or else Name = "hollow_rectangle" or else Name = "i_shape"
                    or else Name = "semicircle" or else Name = "tee";
               begin
                  if not Skip and then not Mentioned (Sources, Ada_Name (Name)) then
                     Missing := Missing + 1;
                     Ada.Text_IO.Put_Line ("missing in ada/src: " & Name);
                  end if;
               end;
            end if;
            From := Stop + 1;
         end;
         exit when From > Header'Last;
      end loop;
      Assert (Missing = 0, "C header functions missing from the Ada sources: see the list above");
   end Header_Names_Are_In_Ada;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Header_Names_Are_In_Ada'Access, "header functions are in the Ada sources");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("header coverage");
   end Name;
end Ricemath_Header_Coverage_Tests;
