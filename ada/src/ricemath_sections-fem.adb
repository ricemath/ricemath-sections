package body Ricemath_Sections.Fem is
   use Errors;
   use Math;

   type Triple is array (1 .. 3) of Real;
   type Element is record
      Id         : Triangle;
      X, Y, B, C : Triple;
      Det, Area  : Real;
   end record;
   type Mesh_Info (Ok : Boolean := False) is record
      Fault : Error;
      case Ok is
         when True =>
            Ox, Oy, Scale : Real;

         when False =>
            null;
      end case;
   end record;
   type Attempt is record
      Ok    : Boolean := False;
      Fault : Error;
   end record;
   type Load_Kind is (Torsion_Load, Axial_Load, Particular_Load);

   function Input_Error (Name, Reason : String) return Error
   is ((Invalid_Input, To_Text (Name), To_Text (Reason)));
   function Range_Error (Name : String) return Error
   is ((Out_Of_Range, To_Text (Name)));
   function Failed (Fault : Error) return Attempt
   is (False, Fault);
   function Passed return Attempt
   is (True, (Kind => Zero_Area));

   function Sat_Mul (Count, Factor : Natural) return Natural is
   begin
      if Factor = 0 or else Count <= Natural'Last / Factor then
         return Count * Factor;
      end if;
      return Natural'Last;
   end Sat_Mul;

   function Sat_Add (Left, Right : Natural) return Natural is
   begin
      if Left <= Natural'Last - Right then
         return Left + Right;
      end if;
      return Natural'Last;
   end Sat_Add;

   function Fem_Work_Len (Count : Natural) return Natural
   is (Sat_Mul (Count, 5));
   function Shear_Work_Len (Count : Natural) return Natural
   is (Sat_Mul (Count, 7));

   function Sum3 (V : Triple) return Real
   is (V (1) + V (2) + V (3));
   function Dot3 (U, V : Triple) return Real
   is (U (1) * V (1) + U (2) * V (2) + U (3) * V (3));
   function Half_Of (Det : Real) return Real
   is (if Det > 0.0 then 0.5 else -0.5);
   function Combine (S : Real; U : Triple; T : Real; V : Triple) return Triple
   is [S * U (1) + T * V (1), S * U (2) + T * V (2), S * U (3) + T * V (3)];

   function Slot (Work : Reals; Offset, Index : Natural) return Natural
   is (Work'First + Offset + Index);
   function Slot (Work : Reals; Offset, Index : Natural) return Real
   is (Work (Slot (Work, Offset, Index)));
   procedure Set_Slot
     (Work : in out Reals; Offset, Index : Natural; Value : Real) is
   begin
      Work (Slot (Work, Offset, Index)) := Value;
   end Set_Slot;
   procedure Add_Slot
     (Work : in out Reals; Offset, Index : Natural; Value : Real)
   is
      Place : constant Natural := Slot (Work, Offset, Index);
   begin
      Work (Place) := Work (Place) + Value;
   end Add_Slot;
   procedure Zero_Span (Work : in out Reals; Offset, Count : Natural) is
   begin
      for I in 1 .. Count loop
         Set_Slot (Work, Offset, I - 1, 0.0);
      end loop;
   end Zero_Span;
   function Inner (Work : Reals; Left, Right, Count : Natural) return Real is
      Sum : Real := 0.0;
   begin
      for I in 1 .. Count loop
         Sum := Sum + Slot (Work, Left, I - 1) * Slot (Work, Right, I - 1);
      end loop;
      return Sum;
   end Inner;

   function Make_Element
     (Node_List : Nodes; Tri : Triangle; Ox, Oy, Scale : Real) return Element
   is
      E : Element;
      P : Node;
   begin
      E.Id := Tri;
      for K in 1 .. 3 loop
         P := Node_List (Node_List'First + Tri (K));
         E.X (K) := (P.X - Ox) / Scale;
         E.Y (K) := (P.Y - Oy) / Scale;
      end loop;
      E.B := [E.Y (2) - E.Y (3), E.Y (3) - E.Y (1), E.Y (1) - E.Y (2)];
      E.C := [E.X (3) - E.X (2), E.X (1) - E.X (3), E.X (2) - E.X (1)];
      E.Det := E.C (3) * E.B (2) - E.C (2) * E.B (3);
      E.Area := abs (E.Det) * 0.5;
      return E;
   end Make_Element;

   function Values (E : Element; Work : Reals; Offset : Natural) return Triple
   is [Slot (Work, Offset, E.Id (1)),
       Slot (Work, Offset, E.Id (2)),
       Slot (Work, Offset, E.Id (3))];

   function Grad (E : Element; Work : Reals; Offset : Natural) return Node is
      V : constant Triple := Values (E, Work, Offset);
   begin
      return (Dot3 (E.B, V) / E.Det, Dot3 (E.C, V) / E.Det);
   end Grad;

   function Product (E : Element; U, V : Triple) return Real
   is (E.Area / 12.0 * (Dot3 (U, V) + Sum3 (U) * Sum3 (V)));

   function Torsion_Vector (E : Element) return Triple is
      S  : constant Real := Half_Of (E.Det);
      Xm : constant Real := Sum3 (E.X) / 3.0;
      Ym : constant Real := Sum3 (E.Y) / 3.0;
   begin
      return Combine (S * Ym, E.B, -S * Xm, E.C);
   end Torsion_Vector;

   function Axial_Vector (E : Element; A, B : Real) return Triple is
      F : constant Triple := Combine (A, E.X, B, E.Y);
      W : constant Real := E.Area / 12.0;
   begin
      return Combine (W, F, W * Sum3 (F), [1.0, 1.0, 1.0]);
   end Axial_Vector;

   procedure Quadrature
     (E : Element; Visit : access procedure (X, Y, Weight : Real))
   is
      D                              : constant Real := Sqrt (0.15);
      Side                           : constant Real := 5.0 / 18.0;
      Middle                         : constant Real := 4.0 / 9.0;
      U_At                           : constant Triple :=
        [0.5 - D, 0.5, 0.5 + D];
      W_At                           : constant Triple := [Side, Middle, Side];
      U, V, N1, N2, N3, X, Y, Weight : Real;
   begin
      for I in 1 .. 3 loop
         for J in 1 .. 3 loop
            U := U_At (I);
            V := U_At (J);
            N1 := 1.0 - U;
            N2 := U * (1.0 - V);
            N3 := U * V;
            X := N1 * E.X (1) + N2 * E.X (2) + N3 * E.X (3);
            Y := N1 * E.Y (1) + N2 * E.Y (2) + N3 * E.Y (3);
            Weight := (E.Area + E.Area) * U * W_At (I) * W_At (J);
            Visit (X, Y, Weight);
         end loop;
      end loop;
   end Quadrature;

   function Particular_Vector (E : Element; A, B : Real) return Triple is
      Hx, Hy : Real := 0.0;
      procedure Add (X, Y, Weight : Real) is
      begin
         Hx := Hx + Weight * (A * Y * Y * 0.5);
         Hy := Hy + Weight * (B * X * X * 0.5);
      end Add;
   begin
      Quadrature (E, Add'Access);
      return Combine (-Hx / E.Det, E.B, -Hy / E.Det, E.C);
   end Particular_Vector;

   function Bounds
     (Node_List : Nodes; Triangle_List : Triangles) return Mesh_Info
   is
      First : Node;
      Scale : Real := 0.0;
      D     : Real;
   begin
      if Node_List'Length < 3 then
         return (False, (Too_Few_Vertices, Node_List'Length));
      end if;
      if Triangle_List'Length < 2 then
         return
           (False,
            Input_Error ("triangles", "at least 2 triangles are needed"));
      end if;
      First := Node_List (Node_List'First);
      for P of Node_List loop
         if not Is_Finite (P.X) or else not Is_Finite (P.Y) then
            return
              (False, Input_Error ("nodes", "a coordinate is not finite"));
         end if;
         D := abs (P.X - First.X);
         if D > Scale then
            Scale := D;
         end if;
         D := abs (P.Y - First.Y);
         if D > Scale then
            Scale := D;
         end if;
      end loop;
      for Tri of Triangle_List loop
         for K in 1 .. 3 loop
            if Tri (K) >= Node_List'Length then
               return
                 (False,
                  Input_Error ("triangles", "a node index is out of range"));
            end if;
         end loop;
      end loop;
      if not Is_Finite (Scale) then
         return (False, Range_Error ("nodes"));
      end if;
      if Scale <= 0.0 then
         return (False, (Kind => Zero_Area));
      end if;
      return (True, (Kind => Zero_Area), First.X, First.Y, Scale);
   end Bounds;

   function Longest (E : Element) return Real is
      Edge, Best : Real := 0.0;
   begin
      for K in 1 .. 3 loop
         Edge := E.B (K) * E.B (K) + E.C (K) * E.C (K);
         if Edge > Best then
            Best := Edge;
         end if;
      end loop;
      return Best;
   end Longest;

   function Place
     (Node_List : Nodes; Triangle_List : Triangles; Ox, Oy, Scale : Real)
      return Mesh_Info
   is
      Area, Sx, Sy : Real := 0.0;
      E            : Element;
   begin
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         if abs (E.Det) <= 8.0 * Epsilon * Longest (E) then
            return (False, (Kind => Zero_Area));
         end if;
         Area := Area + E.Area;
         Sx := Sx + E.Area * (Sum3 (E.X) / 3.0);
         Sy := Sy + E.Area * (Sum3 (E.Y) / 3.0);
      end loop;
      return
        (True,
         (Kind => Zero_Area),
         Ox + Sx / Area * Scale,
         Oy + Sy / Area * Scale,
         Scale);
   end Place;

   function Check_Mesh
     (Node_List : Nodes; Triangle_List : Triangles) return Mesh_Info
   is
      Info : constant Mesh_Info := Bounds (Node_List, Triangle_List);
   begin
      if not Info.Ok then
         return Info;
      end if;
      return Place (Node_List, Triangle_List, Info.Ox, Info.Oy, Info.Scale);
   end Check_Mesh;

   function Connect
     (Triangle_List : Triangles; Work : in out Reals; Count : Natural)
      return Attempt
   is
      Changed, Seen : Boolean;
      Tri           : Triangle;
   begin
      Zero_Span (Work, 0, Count);
      Set_Slot (Work, 0, Triangle_List (Triangle_List'First) (1), 1.0);
      loop
         Changed := False;
         for Pass in 1 .. 2 loop
            for I in Triangle_List'Range loop
               if Pass = 1 then
                  Tri := Triangle_List (I);
               else
                  Tri :=
                    Triangle_List
                      (Triangle_List'Last - (I - Triangle_List'First));
               end if;
               Seen := False;
               for K in 1 .. 3 loop
                  if Slot (Work, 0, Tri (K)) > 0.5 then
                     Seen := True;
                  end if;
               end loop;
               if Seen then
                  for K in 1 .. 3 loop
                     if Slot (Work, 0, Tri (K)) <= 0.5 then
                        Set_Slot (Work, 0, Tri (K), 1.0);
                        Changed := True;
                     end if;
                  end loop;
               end if;
            end loop;
         end loop;
         exit when not Changed;
      end loop;
      for I in 1 .. Count loop
         if Slot (Work, 0, I - 1) <= 0.5 then
            return
              Failed
                (Input_Error
                   ("triangles",
                    "the mesh has an unused node or separate pieces"));
         end if;
      end loop;
      return Passed;
   end Connect;

   function Load_Of (E : Element; Kind : Load_Kind; A, B : Real) return Triple
   is
   begin
      case Kind is
         when Torsion_Load    =>
            return Torsion_Vector (E);

         when Axial_Load      =>
            return Axial_Vector (E, A, B);

         when Particular_Load =>
            return Particular_Vector (E, A, B);
      end case;
   end Load_Of;

   procedure Assemble
     (Work             : in out Reals;
      Node_List        : Nodes;
      Triangle_List    : Triangles;
      Ox, Oy, Scale    : Real;
      R_At, Q_At, D_At : Natural;
      Kind             : Load_Kind;
      A, B             : Real)
   is
      E    : Element;
      Load : Triple;
   begin
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         Load := Load_Of (E, Kind, A, B);
         for K in 1 .. 3 loop
            Add_Slot (Work, R_At, E.Id (K), Load (K));
            Add_Slot (Work, Q_At, E.Id (K), abs (Load (K)));
            Add_Slot
              (Work,
               D_At,
               E.Id (K),
               (E.B (K) * E.B (K) + E.C (K) * E.C (K)) / (4.0 * E.Area));
         end loop;
      end loop;
   end Assemble;

   procedure Matvec
     (Work          : in out Reals;
      Node_List     : Nodes;
      Triangle_List : Triangles;
      Ox, Oy, Scale : Real;
      P_At, Q_At    : Natural;
      Count         : Natural)
   is
      E : Element;
      G : Node;
      H : Real;
   begin
      Zero_Span (Work, Q_At, Count);
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         G := Grad (E, Work, P_At);
         H := Half_Of (E.Det);
         for K in 1 .. 3 loop
            Add_Slot
              (Work, Q_At, E.Id (K), (E.B (K) * G.X + E.C (K) * G.Y) * H);
         end loop;
      end loop;
   end Matvec;

   procedure One_Step
     (Work                   : in out Reals;
      Node_List              : Nodes;
      Triangle_List          : Triangles;
      Ox, Oy, Scale          : Real;
      W_At, R_At, P_At, Q_At : Natural;
      D_At                   : Natural;
      Count                  : Natural;
      Project                : Boolean;
      Rz                     : in out Real;
      Stop                   : out Boolean)
   is
      Curv, Alpha, Total, Next, Beta, Mean, R, D, P : Real;
   begin
      Stop := False;
      Matvec
        (Work, Node_List, Triangle_List, Ox, Oy, Scale, P_At, Q_At, Count);
      Curv := Inner (Work, P_At, Q_At, Count);
      if Curv <= 0.0 then
         Stop := True;
         return;
      end if;
      Alpha := Rz / Curv;
      Total := 0.0;
      for I in 1 .. Count loop
         Add_Slot (Work, W_At, I - 1, Alpha * Slot (Work, P_At, I - 1));
         Add_Slot (Work, R_At, I - 1, -Alpha * Slot (Work, Q_At, I - 1));
         Total := Total + Slot (Work, R_At, I - 1);
      end loop;
      if Project then
         Mean := Total / Real (Count);
         for I in 1 .. Count loop
            Add_Slot (Work, R_At, I - 1, -Mean);
         end loop;
      end if;
      Next := 0.0;
      for I in 1 .. Count loop
         R := Slot (Work, R_At, I - 1);
         D := Slot (Work, D_At, I - 1);
         Next := Next + R * R / D;
      end loop;
      Beta := Next / Rz;
      Rz := Next;
      for I in 1 .. Count loop
         R := Slot (Work, R_At, I - 1);
         D := Slot (Work, D_At, I - 1);
         P := Slot (Work, P_At, I - 1);
         Set_Slot (Work, P_At, I - 1, R / D + Beta * P);
      end loop;
   end One_Step;

   function Below
     (Work : Reals; R_At, Count : Natural; Limit : Real) return Boolean
   is (Inner (Work, R_At, R_At, Count) <= Limit);

   function Run_Solve
     (Work          : in out Reals;
      Node_List     : Nodes;
      Triangle_List : Triangles;
      Ox, Oy, Scale : Real;
      W_At          : Natural;
      Project       : Boolean;
      Kind          : Load_Kind;
      A, B          : Real) return Attempt
   is
      Count               : constant Natural := Node_List'Length;
      R_At                : constant Natural := W_At + Count;
      P_At                : constant Natural := R_At + Count;
      Q_At                : constant Natural := P_At + Count;
      D_At                : constant Natural := Q_At + Count;
      Reference, Target   : Real;
      Loose, Rz, Tight, D : Real;
      Remaining           : Natural;
      Stop                : Boolean;
   begin
      Zero_Span (Work, W_At, Count);
      Zero_Span (Work, R_At, Count);
      Zero_Span (Work, Q_At, Count);
      Zero_Span (Work, D_At, Count);
      Assemble
        (Work,
         Node_List,
         Triangle_List,
         Ox,
         Oy,
         Scale,
         R_At,
         Q_At,
         D_At,
         Kind,
         A,
         B);
      Reference := Inner (Work, Q_At, Q_At, Count);
      Tight := 16.0 * Epsilon;
      Target := Tight * Tight * Reference;
      Loose := Epsilon * Reference;
      for I in 1 .. Count loop
         D := Slot (Work, D_At, I - 1);
         if D <= 0.0 then
            return Failed (Range_Error ("warping_function"));
         end if;
         Set_Slot (Work, P_At, I - 1, Slot (Work, R_At, I - 1) / D);
      end loop;
      Rz := Inner (Work, R_At, P_At, Count);
      Remaining := Sat_Add (Sat_Mul (Count, 10), 200);
      loop
         exit when Remaining = 0;
         Remaining := Remaining - 1;
         if Below (Work, R_At, Count, Target) then
            return Passed;
         end if;
         One_Step
           (Work,
            Node_List,
            Triangle_List,
            Ox,
            Oy,
            Scale,
            W_At,
            R_At,
            P_At,
            Q_At,
            D_At,
            Count,
            Project,
            Rz,
            Stop);
         exit when Stop;
      end loop;
      if Below (Work, R_At, Count, Loose) then
         return Passed;
      end if;
      return Failed (Range_Error ("warping_function"));
   end Run_Solve;

   function Integrate_J
     (Work          : Reals;
      Node_List     : Nodes;
      Triangle_List : Triangles;
      Ox, Oy, Scale : Real) return Real
   is
      J      : Real := 0.0;
      E      : Element;
      G      : Node;
      Xm, Ym : Real;
      Dx, Dy : Triple;
   begin
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         G := Grad (E, Work, 0);
         Xm := Sum3 (E.X) / 3.0;
         Ym := Sum3 (E.Y) / 3.0;
         for K in 1 .. 3 loop
            Dx (K) := E.X (K) - Xm;
            Dy (K) := E.Y (K) - Ym;
         end loop;
         J :=
           J
           + E.Area * ((G.X - Ym) * (G.X - Ym) + (G.Y + Xm) * (G.Y + Xm))
           + Product (E, Dx, Dx)
           + Product (E, Dy, Dy);
      end loop;
      return J;
   end Integrate_J;

   procedure Section_Sums
     (Work                        : Reals;
      Node_List                   : Nodes;
      Triangle_List               : Triangles;
      Ox, Oy, Scale               : Real;
      Area, Ixx, Iyy, Ixy, Wx, Wy : out Real)
   is
      E : Element;
      V : Triple;
   begin
      Area := 0.0;
      Ixx := 0.0;
      Iyy := 0.0;
      Ixy := 0.0;
      Wx := 0.0;
      Wy := 0.0;
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         V := Values (E, Work, 0);
         Area := Area + E.Area;
         Ixx := Ixx + Product (E, E.Y, E.Y);
         Iyy := Iyy + Product (E, E.X, E.X);
         Ixy := Ixy + Product (E, E.X, E.Y);
         Wx := Wx + Product (E, V, E.X);
         Wy := Wy + Product (E, V, E.Y);
      end loop;
   end Section_Sums;

   function Rescale
     (Value, Scale : Real; Power : Natural; Name : String) return Real_Result
   is
      Out_Value : Real := Value;
   begin
      for I in 1 .. Power loop
         Out_Value := Out_Value * Scale;
      end loop;
      if Is_Finite (Out_Value)
        and then not (abs (Out_Value) < Min_Positive
                      and then abs (Value) > Epsilon)
      then
         return (True, (Kind => Zero_Area), Out_Value);
      end if;
      return (False, Range_Error (Name));
   end Rescale;

   function Prepared
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Work          : in out Reals;
      Needed        : Natural;
      Reason        : String;
      Info          : out Mesh_Info) return Attempt
   is
      Step : Attempt;
   begin
      Info := Check_Mesh (Node_List, Triangle_List);
      if not Info.Ok then
         return Failed (Info.Fault);
      end if;
      if Work'Length < Needed then
         return Failed (Input_Error ("work", Reason));
      end if;
      Step := Connect (Triangle_List, Work, Node_List'Length);
      if not Step.Ok then
         return Step;
      end if;
      return
        Run_Solve
          (Work,
           Node_List,
           Triangle_List,
           Info.Ox,
           Info.Oy,
           Info.Scale,
           0,
           False,
           Torsion_Load,
           0.0,
           0.0);
   end Prepared;

   function Torsion_Constant_Fem
     (Node_List : Nodes; Triangle_List : Triangles; Work : in out Reals)
      return Real_Result
   is
      Info : Mesh_Info;
      Step : Attempt;
   begin
      Step :=
        Prepared
          (Node_List,
           Triangle_List,
           Work,
           Fem_Work_Len (Node_List'Length),
           "shorter than fem_work_len(nodes)",
           Info);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      return
        Rescale
          (Integrate_J
             (Work, Node_List, Triangle_List, Info.Ox, Info.Oy, Info.Scale),
           Info.Scale,
           4,
           "torsion_constant");
   end Torsion_Constant_Fem;

   function Local_Pole
     (Work          : Reals;
      Node_List     : Nodes;
      Triangle_List : Triangles;
      Ox, Oy, Scale : Real;
      X, Y          : out Real) return Attempt
   is
      Area, Ixx, Iyy, Ixy, Wx, Wy, Det : Real;
   begin
      Section_Sums
        (Work,
         Node_List,
         Triangle_List,
         Ox,
         Oy,
         Scale,
         Area,
         Ixx,
         Iyy,
         Ixy,
         Wx,
         Wy);
      Det := Ixx * Iyy - Ixy * Ixy;
      if Det <= Epsilon * Ixx * Iyy then
         X := 0.0;
         Y := 0.0;
         return Failed ((Kind => Zero_Area));
      end if;
      X := (Wx * Ixy - Iyy * Wy) / Det;
      Y := (Wx * Ixx - Ixy * Wy) / Det;
      return Passed;
   end Local_Pole;

   function Shear_Centre_Trefftz
     (Node_List : Nodes; Triangle_List : Triangles; Work : in out Reals)
      return Centre_Result
   is
      Info         : Mesh_Info;
      Step         : Attempt;
      Lx, Ly, X, Y : Real;
   begin
      Step :=
        Prepared
          (Node_List,
           Triangle_List,
           Work,
           Fem_Work_Len (Node_List'Length),
           "shorter than fem_work_len(nodes)",
           Info);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      Step :=
        Local_Pole
          (Work,
           Node_List,
           Triangle_List,
           Info.Ox,
           Info.Oy,
           Info.Scale,
           Lx,
           Ly);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      X := Info.Ox + Lx * Info.Scale;
      Y := Info.Oy + Ly * Info.Scale;
      if Is_Finite (X) and then Is_Finite (Y) then
         return (True, (Kind => Zero_Area), X, Y);
      end if;
      return (False, Range_Error ("shear_centre"));
   end Shear_Centre_Trefftz;

   function Warping_Constant_Fem
     (Node_List : Nodes; Triangle_List : Triangles; Work : in out Reals)
      return Real_Result
   is
      Info                  : Mesh_Info;
      Step                  : Attempt;
      Lx, Ly                : Real;
      P                     : Node;
      Area, First, Mean, Cw : Real := 0.0;
      E                     : Element;
      V                     : Triple;
   begin
      Step :=
        Prepared
          (Node_List,
           Triangle_List,
           Work,
           Fem_Work_Len (Node_List'Length),
           "shorter than fem_work_len(nodes)",
           Info);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      Step :=
        Local_Pole
          (Work,
           Node_List,
           Triangle_List,
           Info.Ox,
           Info.Oy,
           Info.Scale,
           Lx,
           Ly);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      for I in 1 .. Node_List'Length loop
         P := Node_List (Node_List'First + I - 1);
         Set_Slot
           (Work,
            0,
            I - 1,
            Slot (Work, 0, I - 1)
            + Lx * ((P.Y - Info.Oy) / Info.Scale)
            - Ly * ((P.X - Info.Ox) / Info.Scale));
      end loop;
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Info.Ox, Info.Oy, Info.Scale);
         Area := Area + E.Area;
         First := First + E.Area * Sum3 (Values (E, Work, 0)) / 3.0;
      end loop;
      Mean := First / Area;
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Info.Ox, Info.Oy, Info.Scale);
         V := Values (E, Work, 0);
         for K in 1 .. 3 loop
            V (K) := V (K) - Mean;
         end loop;
         Cw := Cw + Product (E, V, V);
      end loop;
      return Rescale (Cw, Info.Scale, 6, "warping_constant");
   end Warping_Constant_Fem;

   function Direction
     (Work                   : in out Reals;
      Node_List              : Nodes;
      Triangle_List          : Triangles;
      Ox, Oy, Scale          : Real;
      A, B, Mu, Ux, Uy, Area : Real;
      Cowper                 : Boolean) return Real_Result
   is
      Count                : constant Natural := Node_List'Length;
      Step                 : Attempt;
      Cross, Polar, Couple : Real := 0.0;
      Total                : Real := 0.0;
      E                    : Element;
      G0, G1, Gw           : Node;
      procedure Add_Cross (X, Y, Weight : Real) is
         Hx : constant Real := A * Y * Y * 0.5;
         Hy : constant Real := B * X * X * 0.5;
         Sx : constant Real := G0.X + Mu * (G1.X + Hx);
         Sy : constant Real := G0.Y + Mu * (G1.Y + Hy);
         Tx : constant Real := Gw.X - Y;
         Ty : constant Real := Gw.Y + X;
      begin
         Cross := Cross + Weight * (Sx * Tx + Sy * Ty);
         Polar := Polar + Weight * (Tx * Tx + Ty * Ty);
      end Add_Cross;
      procedure Add_Energy (X, Y, Weight : Real) is
         Hx      : constant Real := A * Y * Y * 0.5;
         Hy      : constant Real := B * X * X * 0.5;
         Sx      : constant Real := G0.X + Mu * (G1.X + Hx);
         Sy      : constant Real := G0.Y + Mu * (G1.Y + Hy);
         Half_Mu : constant Real := Mu * 0.5;
         Squares : constant Real := (X * X - Y * Y) * 0.5;
         Gx, Gy  : Real;
      begin
         if Cowper then
            Gx := Sx + Half_Mu * (A * Squares + B * X * Y) - Couple * Gw.X;
            Gy := Sy + Half_Mu * (A * X * Y - B * Squares) - Couple * Gw.Y;
            Total :=
              Total
              + Weight * ((G0.X - Ux / Area) * Gx + (G0.Y - Uy / Area) * Gy);
         else
            Gx := Sx - Couple * (Gw.X - Y);
            Gy := Sy - Couple * (Gw.Y + X);
            Total := Total + Weight * (Gx * Gx + Gy * Gy);
         end if;
      end Add_Energy;
   begin
      Step :=
        Run_Solve
          (Work,
           Node_List,
           Triangle_List,
           Ox,
           Oy,
           Scale,
           Count,
           True,
           Axial_Load,
           A,
           B);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      Step :=
        Run_Solve
          (Work,
           Node_List,
           Triangle_List,
           Ox,
           Oy,
           Scale,
           Count + Count,
           True,
           Particular_Load,
           A,
           B);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         G0 := Grad (E, Work, Count);
         G1 := Grad (E, Work, Count + Count);
         Gw := Grad (E, Work, 0);
         Quadrature (E, Add_Cross'Access);
      end loop;
      if Polar <= 0.0 or else not Is_Finite (Polar) then
         return (False, Range_Error ("shear_area"));
      end if;
      Couple := Cross / Polar;
      if Cowper then
         Total := 1.0 / Area;
      end if;
      for Tri of Triangle_List loop
         E := Make_Element (Node_List, Tri, Ox, Oy, Scale);
         G0 := Grad (E, Work, Count);
         G1 := Grad (E, Work, Count + Count);
         Gw := Grad (E, Work, 0);
         Quadrature (E, Add_Energy'Access);
      end loop;
      if Total > 0.0 and then Is_Finite (Total) then
         return (True, (Kind => Zero_Area), 1.0 / Total);
      end if;
      return (False, Range_Error ("shear_area"));
   end Direction;

   function Areas_Of
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Poisson_Ratio : Real;
      Work          : in out Reals;
      Cowper        : Boolean) return Shear_Result
   is
      Info                                 : Mesh_Info;
      Step                                 : Attempt;
      Area, Ixx, Iyy, Ixy, Wx, Wy, Det, Mu : Real;
      Along, Scaled                        : Real_Result;
      Areas                                : Shear_Areas;
   begin
      if not (Poisson_Ratio > -1.0 and then Poisson_Ratio <= 0.5) then
         return
           (False,
            Input_Error ("poisson_ratio", "must be above -1 and at most 0.5"));
      end if;
      Step :=
        Prepared
          (Node_List,
           Triangle_List,
           Work,
           Shear_Work_Len (Node_List'Length),
           "shorter than shear_work_len(nodes)",
           Info);
      if not Step.Ok then
         return (False, Step.Fault);
      end if;
      Section_Sums
        (Work,
         Node_List,
         Triangle_List,
         Info.Ox,
         Info.Oy,
         Info.Scale,
         Area,
         Ixx,
         Iyy,
         Ixy,
         Wx,
         Wy);
      Det := Ixx * Iyy - Ixy * Ixy;
      if Det <= Epsilon * Ixx * Iyy then
         return (False, (Kind => Zero_Area));
      end if;
      Mu := Poisson_Ratio / (1.0 + Poisson_Ratio);
      Along :=
        Direction
          (Work,
           Node_List,
           Triangle_List,
           Info.Ox,
           Info.Oy,
           Info.Scale,
           Ixx / Det,
           -Ixy / Det,
           Mu,
           1.0,
           0.0,
           Area,
           Cowper);
      if not Along.Ok then
         return (False, Along.Fault);
      end if;
      Scaled := Rescale (Along.Value, Info.Scale, 2, "shear_area");
      if not Scaled.Ok then
         return (False, Scaled.Fault);
      end if;
      Areas.Asy := Scaled.Value;
      Areas.Ky := Along.Value / Area;
      Along :=
        Direction
          (Work,
           Node_List,
           Triangle_List,
           Info.Ox,
           Info.Oy,
           Info.Scale,
           -Ixy / Det,
           Iyy / Det,
           Mu,
           0.0,
           1.0,
           Area,
           Cowper);
      if not Along.Ok then
         return (False, Along.Fault);
      end if;
      Scaled := Rescale (Along.Value, Info.Scale, 2, "shear_area");
      if not Scaled.Ok then
         return (False, Scaled.Fault);
      end if;
      Areas.Asz := Scaled.Value;
      Areas.Kz := Along.Value / Area;
      return (True, (Kind => Zero_Area), Areas);
   end Areas_Of;

   function Shear_Areas_Pilkey
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Poisson_Ratio : Real;
      Work          : in out Reals) return Shear_Result
   is (Areas_Of (Node_List, Triangle_List, Poisson_Ratio, Work, False));

   function Shear_Areas_Cowper
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Poisson_Ratio : Real;
      Work          : in out Reals) return Shear_Result
   is (Areas_Of (Node_List, Triangle_List, Poisson_Ratio, Work, True));
end Ricemath_Sections.Fem;
