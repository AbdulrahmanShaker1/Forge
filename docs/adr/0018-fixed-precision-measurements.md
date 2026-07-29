# ADR 0018: Fixed-precision measurements

**Status:** Accepted. Canonical measurable values will use signed scaled integers plus an explicit decimal scale compatible with the unit definition, never IEEE floating point; domain constructors will validate scale compatibility and checked arithmetic, persistence will store the integer and scale separately, and formatting will preserve the user-intended precision.
