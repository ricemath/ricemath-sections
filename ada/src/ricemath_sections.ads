--  Section properties of plane shapes: Ada 2022 port of the Rust crate.

package Ricemath_Sections
  with SPARK_Mode => On, Pure
is
   --  The version of the crate, as in Cargo.toml.
   Version : constant String := "0.1.1";

   --  Maximum number of lanes held at once in a batch (Rust BATCH_CHUNK).
   Batch_Chunk : constant := 64;
end Ricemath_Sections;
