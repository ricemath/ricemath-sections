--  Check of the uncertain forms (no AUnit): plain literal calls compile
--  without a qualified expression, the reference table, near_limit, errors.
--  Usage: uncertain_check tests/data/uncertain_reference.tsv
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Torsion;
with Ricemath_Sections.Transform;
with Ricemath_Sections.Uncertain;

procedure Uncertain_Check is
   package T is new Ricemath_Sections.Torsion (Long_Float);
   package X is new Ricemath_Sections.Transform (Long_Float);
   package U is new Ricemath_Sections.Uncertain (Long_Float);
   use U;
   use type Ricemath_Sections.Errors.Error_Kind;

   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * Long_Float'Max (1.0, abs B));

   type Numbers is array (1 .. 6) of Long_Float;

   --  Split "a,b,c" into numbers.
   procedure Parse (S : String; V : out Numbers; N : out Natural) is
      First : Positive := S'First;
   begin
      V := [others => 0.0];
      N := 0;
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ',' then
            N := N + 1;
            V (N) := Long_Float'Value (S (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
   end Parse;

   procedure Row (Fn, Outn, Inputs, Grads : String) is
      V, G   : Numbers;
      N, Ng  : Natural;
      Out_Of : U.Output;
      Moms   : U.Moments_Result;
      Plain  : Long_Float := 0.0;
      Mm     : array (1 .. 6) of U.Measured;
      Ok     : Boolean := True;
   begin
      Parse (Inputs, V, N);
      Parse (Grads, G, Ng);
      for I in 1 .. 6 loop
         Mm (I) := (V (I), 1.0);
      end loop;
      if Fn = "torsion_circle" then
         declare
            R : constant U.Result := Torsion_Circle (Mm (1));
         begin
            Ok := R.Ok;
            Plain := T.Torsion_Circle (V (1)).Value;
            Out_Of := R.Item;
         end;
      elsif Fn = "torsion_hollow_circle" then
         declare
            R : constant U.Result := Torsion_Hollow_Circle (Mm (1), Mm (2));
         begin
            Ok := R.Ok;
            Plain := T.Torsion_Hollow_Circle (V (1), V (2)).Value;
            Out_Of := R.Item;
         end;
      elsif Fn = "torsion_ellipse" then
         declare
            R : constant U.Result := Torsion_Ellipse (Mm (1), Mm (2));
         begin
            Ok := R.Ok;
            Plain := T.Torsion_Ellipse (V (1), V (2)).Value;
            Out_Of := R.Item;
         end;
      elsif Fn = "torsion_equilateral_triangle" then
         declare
            R : constant U.Result := Torsion_Equilateral_Triangle (Mm (1));
         begin
            Ok := R.Ok;
            Plain := T.Torsion_Equilateral_Triangle (V (1)).Value;
            Out_Of := R.Item;
         end;
      elsif Fn = "torsion_rectangle" then
         declare
            R : constant U.Result := Torsion_Rectangle (Mm (1), Mm (2));
         begin
            Ok := R.Ok;
            Plain := T.Torsion_Rectangle (V (1), V (2)).Value;
            Out_Of := R.Item;
         end;
      elsif Fn = "principal" then
         declare
            R : constant U.Principal_Result :=
              Principal
                ((V (1), 1.0E-3), (V (2), 1.0E-3), (V (3), 1.0E-3));
            Q : constant X.Values.Principal :=
              X.Principal ((V (1), V (2), V (3)));
         begin
            Ok := R.Ok;
            if Ok then
               if Outn = "i1" then
                  Out_Of := R.Item.I1;
                  Plain := Q.I1;
               elsif Outn = "i2" then
                  Out_Of := R.Item.I2;
                  Plain := Q.I2;
               else
                  Out_Of := R.Item.Theta;
                  Plain := Q.Theta;
               end if;
            end if;
         end;
      else
         declare
            P : X.Values.Moments;
         begin
            if Fn = "shift" then
               Moms := Shift (Mm (1), Mm (2), Mm (3), Mm (4), Mm (5), Mm (6));
               P := X.Shift ((V (1), V (2), V (3)), V (4), V (5), V (6));
            else
               Moms := Rotate (Mm (1), Mm (2), Mm (3), Mm (4));
               P := X.Rotate ((V (1), V (2), V (3)), V (4));
            end if;
            Ok := Moms.Ok;
            if Ok then
               if Outn = "ixx" then
                  Out_Of := Moms.Item.Ixx;
                  Plain := P.Ixx;
               elsif Outn = "iyy" then
                  Out_Of := Moms.Item.Iyy;
                  Plain := P.Iyy;
               else
                  Out_Of := Moms.Item.Ixy;
                  Plain := P.Ixy;
               end if;
            end if;
         end;
      end if;
      Check (Ok, Fn & " status");
      if not Ok then
         return;
      end if;
      Check (Value_Of (Out_Of) = Plain, Fn & " value bits");
      Check (Out_Of.Count = N and then N = Ng, Fn & " gradient length");
      for I in 1 .. N loop
         Check (Close (Out_Of.Grad (I), G (I)), Fn & " gradient");
      end loop;
      Rows := Rows + 1;
   end Row;

   procedure Replay (Path : String) is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
            P : array (1 .. 3) of Natural := [others => 0];
            K : Natural := 0;
         begin
            if L'Length > 0 and then L (L'First) /= '#' then
               for I in L'Range loop
                  if L (I) = ASCII.HT then
                     K := K + 1;
                     P (K) := I;
                  end if;
               end loop;
               Row
                 (L (L'First .. P (1) - 1),
                  L (P (1) + 1 .. P (2) - 1),
                  L (P (2) + 1 .. P (3) - 1),
                  L (P (3) + 1 .. L'Last));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
   end Replay;
begin
   Replay (Ada.Command_Line.Argument (1));
   --  The principal reference table (theta is unavailable only at the cone
   --  and on the jump; the rows of the table are all available).
   if Ada.Command_Line.Argument_Count >= 2 then
      Replay (Ada.Command_Line.Argument (2));
   end if;

   --  Plain literal calls: no qualified expression is needed.
   declare
      A : constant T.Torsion_Result := T.Torsion_Circle (10.0);
      B : constant U.Result := Torsion_Circle ((10.0, 0.0));
   begin
      Check (A.Ok and then B.Ok, "plain and uncertain literal calls");
      Check (B.Item.Std_Dev = 0.0 and then B.Item.Note.Kind = None,
             "exact input: std_dev 0, no note");
   end;

   --  near_limit: success status, full result, the note names the input.
   declare
      R : constant U.Result :=
        Torsion_Hollow_Circle ((10.0, 0.0), (4.9, 0.1));
   begin
      Check (R.Ok, "near_limit is not an error");
      Check (R.Item.Note.Kind = Near_Limit and then R.Item.Note.Input = 2,
             "near_limit names the thickness");
      Check (Image (R.Item.Note) = "near_limit: input 2", "note image");
      Check (R.Item.Std_Dev > 0.0, "near_limit gives std_dev");
   end;

   --  A nominal value outside the range is the error of the plain call.
   declare
      R : constant U.Result := Torsion_Circle ((0.0, 0.1));
      P : constant T.Torsion_Result := T.Torsion_Circle (0.0);
   begin
      Check (not R.Ok and then not P.Ok, "nominal value out of range");
      Check
        (R.Fault.Kind = Ricemath_Sections.Errors.Invalid_Input,
         "error kind");
   end;

   --  A negative or NaN std_dev is an error that names std_dev.
   declare
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      R1   : constant U.Result := Torsion_Circle ((10.0, -1.0));
      Nan  : constant Long_Float := Zero / Zero;
      R2   : constant U.Result := Torsion_Circle ((10.0, Nan));
   begin
      Check (not R1.Ok and then not R2.Ok, "bad std_dev is an error");
      Check
        (Ricemath_Sections.Errors.Message (R1.Fault)'Length > 0
         and then Ricemath_Sections.Errors.Image (R1.Fault.Name) = "std_dev",
         "the error names std_dev");
   end;

   --  Reading an unavailable output raises Unavailable_Output.
   declare
      O : constant U.Output :=
        (Value => 0.0, Std_Dev => 0.0, Note => (Unavailable, 1),
         Count => 0, Grad => [others => 0.0]);
      Raised : Boolean := False;
      V : Long_Float;
   begin
      V := Value_Of (O);
      Check (V = 0.0, "unreachable");
   exception
      when Unavailable_Output =>
         Raised := True;
         Check (Raised, "unavailable output raises");
   end;

   --  A negative std_dev on principal is an error that names std_dev.
   declare
      R : constant U.Principal_Result :=
        Principal ((4.0, 0.1), (1.0, 0.1), (2.5, -0.1));
   begin
      Check (not R.Ok, "principal: bad std_dev is an error");
      Check
        (Ricemath_Sections.Errors.Image (R.Fault.Name) = "std_dev",
         "principal: the error names std_dev");
   end;

   if Failures /= 0 then
      Ada.Text_IO.Put_Line ("FAILED:" & Natural'Image (Failures));
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("uncertain: ok," & Natural'Image (Rows) & " rows");
   end if;
end Uncertain_Check;
