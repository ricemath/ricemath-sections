with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Sections.Libm;

package body Ricemath_Fixture is
   use Ada.Strings.Unbounded;

   Tab : constant Character := Character'Val (9);

   function Count_Fields (Line : String) return Positive is
      N : Positive := 1;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Fields;

   function Nth_Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Seen  : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Seen = N then
               return Line (First .. I - 1);
            end if;
            Seen := Seen + 1;
            First := I + 1;
         end if;
      end loop;
      if Seen = N then
         return Line (First .. Line'Last);
      end if;
      raise Fixture_Error with "no field" & N'Image;
   end Nth_Field;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Want   : Natural := 0;
   begin
      Result.Path := To_Unbounded_String (Path);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Want = 0 then
               Want := Count_Fields (Line);
               Result.Columns.Append (Line);
            elsif Count_Fields (Line) /= Want then
               Ada.Text_IO.Close (File);
               raise Fixture_Error
                 with
                   Path
                   & ": line "
                   & Image (Number)
                   & " has "
                   & Image (Count_Fields (Line))
                   & " fields, want "
                   & Image (Want);
            else
               Result.Rows.Append (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Row_Count (T : Table) return Natural
   is (Natural (T.Rows.Length));

   function Field (T : Table; Row, Column : Positive) return String
   is (Nth_Field (T.Rows.Element (Row), Column));

   function Column (T : Table; Name : String) return Natural is
      Head : constant String :=
        (if T.Columns.Is_Empty then "" else T.Columns.First_Element);
   begin
      if Head = "" then
         return 0;
      end if;
      for I in 1 .. Count_Fields (Head) loop
         if Nth_Field (Head, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field_Name (T : Table; Index : Positive) return String
   is (Nth_Field (T.Columns.First_Element, Index));

   function Matches
     (T        : Table;
      Row      : Positive;
      Name     : String;
      Got, Eps : Long_Float;
      Present  : Boolean := True) return Boolean
   is
      package Math is new Ricemath_Sections.Libm (Long_Float);
      function Number (Name : String) return Long_Float is
         V : Long_Float;
         P : Boolean;
      begin
         Parse (Field (T, Row, Column (T, Name)), V, P);
         if not P then
            raise Fixture_Error with "missing replay value " & Name;
         end if;
         return V;
      end Number;
      Text                        : constant String :=
        Field (T, Row, Column (T, Name));
      Want, K, Scale, Delta_Value : Long_Float;
   begin
      if Text = "*" then
         return True;
      elsif Text = "-" then
         return not Present;
      elsif not Present then
         return False;
      end if;
      Want := Number (Name);
      K := Number ("k");
      Scale := abs Want;
      if Name = "cx" then
         Scale := Scale + Number ("c_left") + Number ("c_right");
      elsif Name = "cy" then
         Scale := Scale + Number ("c_bottom") + Number ("c_top");
      elsif Name = "ixy" then
         Scale := Number ("polar");
      elsif Name = "i2" then
         Scale := Number ("i1");
      elsif Name = "r2" then
         Scale := Number ("r1");
         return Within (Got * Got, Want * Want, K, Eps, Scale * Scale);
      elsif Name = "theta" then
         Scale :=
           1.0
           + (Number ("i1") + Number ("i2")) / (Number ("i1") - Number ("i2"));
         Delta_Value := Long_Float'Remainder (Got - Want, Math.Pi);
         return Within (Delta_Value, 0.0, K, Eps, Scale);
      elsif Name = "x_pna" then
         Scale := Number ("x_scale");
      elsif Name = "y_pna" then
         Scale := Number ("y_scale");
      end if;
      return Within (Got, Want, K, Eps, Scale);
   end Matches;

   procedure Parse
     (Item : String; Value : out Long_Float; Present : out Boolean)
   is
      Zero  : constant Long_Float := Long_Float'Value ("0.0");
      Lower : constant String := Ada.Characters.Handling.To_Lower (Item);
      Inf   : constant Long_Float := (Long_Float'Last + Zero) * 2.0;
   begin
      Present := True;
      Value := 0.0;
      if Item = "-" or else Item = "*" then
         Present := False;
      elsif Lower = "nan" or else Lower = "+nan" or else Lower = "-nan" then
         Value := Zero / Zero;
      elsif Lower = "inf" or else Lower = "+inf" or else Lower = "infinity"
      then
         Value := Inf;
      elsif Lower = "-inf" or else Lower = "-infinity" then
         Value := -Inf;
      elsif Item = "" then
         raise Fixture_Error with "empty field";
      else
         Value := Long_Float'Value (Item);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Item;
   end Parse;

   function Within (Got, Want, K, Eps, Scale : Long_Float) return Boolean is
      Tol : constant Long_Float := K * Eps * Scale;
   begin
      if Got /= Got or else Want /= Want then
         return Got /= Got and then Want /= Want;
      elsif Got = Want then
         return True;
      elsif abs Got > Long_Float'Last or else abs Want > Long_Float'Last then
         return False;
      end if;
      return abs (Got - Want) <= Tol;
   end Within;
end Ricemath_Fixture;
