with Ricemath_Sections.Errors;
with Ricemath_Sections.Libm;

--  Finite-element torsion, shear centre, warping and shear areas.
--  Pilkey (2002); Cowper (1966). Locators: missing. Read: none.
generic
   type Real is digits <>;
package Ricemath_Sections.Fem with
   SPARK_Mode => Off  --  The element solver uses floating point arithmetic.
is
   package Math is new Ricemath_Sections.Libm (Real);
   --  One node. Indices in a triangle are offsets from the first node.
   type Node is record
      X, Y : Real := 0.0;
   end record;
   type Nodes is array (Natural range <>) of Node;
   type Triangle is array (1 .. 3) of Natural;
   type Triangles is array (Natural range <>) of Triangle;
   type Reals is array (Natural range <>) of Real;
   --  A scalar result, or the error that Rust returns.
   type Real_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            null;
      end case;
   end record;
   --  A point result in the frame of the nodes.
   type Centre_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            X, Y : Real := 0.0;

         when False =>
            null;
      end case;
   end record;
   --  Rust ShearAreas. Ky = Asy / area, Kz = Asz / area.
   type Shear_Areas is record
      Asy, Asz, Ky, Kz : Real := 0.0;
   end record;
   type Shear_Result (Ok : Boolean := False) is record
      Fault : Errors.Error;
      case Ok is
         when True =>
            Value : Shear_Areas;

         when False =>
            null;
      end case;
   end record;
   --  Values of work space for J, Cw and the shear centre (saturating).
   function Fem_Work_Len (Count : Natural) return Natural;
   --  Values of work space for the shear-area functions (saturating).
   function Shear_Work_Len (Count : Natural) return Natural;
   --  Saint-Venant J. Work is overwritten and holds Fem_Work_Len values.
   --  Errors: Too_Few_Vertices, Invalid_Input, Zero_Area, Out_Of_Range.
   function Torsion_Constant_Fem
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Work          : in out Reals) return Real_Result;
   --  Trefftz shear centre in the frame of Node_List. Errors as J.
   function Shear_Centre_Trefftz
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Work          : in out Reals) return Centre_Result;
   --  Warping constant about the Trefftz centre. Errors as J.
   function Warping_Constant_Fem
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Work          : in out Reals) return Real_Result;
   --  Shear areas by strain energy. Poisson_Ratio is in (-1, 0.5].
   --  Work holds Shear_Work_Len values. Asy follows the first coordinate.
   function Shear_Areas_Pilkey
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Poisson_Ratio : Real;
      Work          : in out Reals) return Shear_Result;
   --  Shear areas by Cowper's mean shear angle. Arguments as Pilkey.
   function Shear_Areas_Cowper
     (Node_List     : Nodes;
      Triangle_List : Triangles;
      Poisson_Ratio : Real;
      Work          : in out Reals) return Shear_Result;
end Ricemath_Sections.Fem;
