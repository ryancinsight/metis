# 0065 — Typed clinical and presentation quantities

Status: Accepted

## Decision

Metis stores clinical and presentation quantities in types that cannot be swapped, and keeps the binary64 results of the existing contracts.

Patient mass and drug concentration are aequitas quantities. Their kilogram and milligram-per-millilitre scales are exactly one, so the frame bytes are the quantity bits. Dose rate, infusion rate and drug-mass rate use transparent canonical newtypes. Projecting those through aequitas and back is not an identity for every finite value, and the frame is a bit-preserving codec. The infusion identity is evaluated in the canonical units. Its factors are the aequitas hour-to-minute scale quotient and the kilo prefix factor, which are the integers 60 and 1000.

Row and column spacing are distinct millimetre newtypes. The aspect division continues to use the stored bits. Pointer presses are aequitas positions and the result is a length, so a displacement is not a point. The host coordinate is stored in metres because that scale is one.

A gradient bearing keeps the authored degree bits. The direction reduction depends on exact remainders, and a radians round trip moves some of those bearings, including −495°, off the diagonal identities. `GradientBearing::angle` is the aequitas projection. Transitions take `std::time::Duration` and still store whole milliseconds. Image crops and device destinations are different rectangle types.

`horae::time::Instant` is not used. horae-time 0.8.0 requires aequitas 0.11.0, and its instant is an f64 simulation clock. Capability token claims stay exact `u64` unix seconds so the MAC bytes do not change. UI durations are wall-clock `std::time::Duration`, not simulation steps.

## Verification

The canonical infusion identity matches the historical product bit for bit on the clinical fixtures, including 0.36 mL/h and 0.54375 mL/h. Spacing aspect tests keep their exact binary64 results. Pointer overflow, signed zero and square-displacement tests keep their bits. Gradient tests, including the diagonal neighbours, match the previous renderer.
