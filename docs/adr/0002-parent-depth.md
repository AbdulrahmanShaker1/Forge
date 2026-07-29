# ADR 0002: Parent depth

**Status:** Accepted. A habit may have at most one parent, and the habit tree may contain no more than three levels including the root; creation, reparenting, and restoration must reject cycles and any operation that would exceed that depth, while persistence constraints and domain tests must preserve the same rule.
