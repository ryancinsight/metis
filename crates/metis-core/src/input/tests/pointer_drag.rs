use super::super::{
    PointerDisplacement, PointerDrag, PointerDragError, PointerPoint, PointerScale,
};

fn point(x: f64, y: f64) -> PointerPoint {
    PointerPoint::try_host(x, y).expect("finite host point")
}

fn scale(x: f64, y: f64) -> PointerScale {
    PointerScale::try_positive(x, y).expect("positive scale")
}

fn basis(origin: [f64; 2], units: [f64; 2]) -> PointerDrag {
    PointerDrag::try_new(point(origin[0], origin[1]), scale(units[0], units[1]))
        .expect("valid drag basis")
}

fn assert_bits_eq(actual: PointerDisplacement, expected: [f64; 2]) {
    let components = actual.components();
    assert_eq!(
        [components[0].to_bits(), components[1].to_bits()],
        [expected[0].to_bits(), expected[1].to_bits()]
    );
}

#[test]
fn displacement_scales_each_axis_from_a_nonzero_origin() {
    let [x, y] = basis([10.0, -3.0], [2.0, 0.5])
        .displacement(point(4.0, 5.0))
        .expect("finite displacement")
        .components();
    assert_eq!(x.to_bits(), (-12.0f64).to_bits());
    assert_eq!(y.to_bits(), 4.0f64.to_bits());
}

#[test]
fn construction_rejects_non_finite_coordinates_and_non_positive_scales() {
    assert_eq!(
        PointerPoint::try_host(f64::NAN, 0.0),
        Err(PointerDragError::InvalidCoordinate)
    );
    for (x, y) in [
        (0.0, 1.0),
        (-0.0, 1.0),
        (-1.0, 1.0),
        (f64::INFINITY, 1.0),
        (1.0, f64::NAN),
    ] {
        assert_eq!(
            PointerScale::try_positive(x, y),
            Err(PointerDragError::InvalidScale)
        );
    }
}

#[test]
fn displacement_distinguishes_invalid_input_from_arithmetic_overflow() {
    let drag = basis([f64::MAX, -f64::MAX], [1.0, 1.0]);
    assert_eq!(
        PointerPoint::try_host(f64::INFINITY, 0.0),
        Err(PointerDragError::InvalidCoordinate)
    );
    assert_eq!(
        drag.displacement(point(-f64::MAX, f64::MAX)),
        Err(PointerDragError::UnrepresentableDisplacement)
    );

    let scaled = basis([0.0, 0.0], [f64::MAX, f64::MIN_POSITIVE]);
    assert_eq!(
        scaled.displacement(point(2.0, 0.0)),
        Err(PointerDragError::UnrepresentableDisplacement)
    );
    let [x, y] = scaled
        .displacement(point(0.0, 0.0))
        .expect("zero displacement")
        .components();
    assert_eq!(x.to_bits(), 0.0f64.to_bits());
    assert_eq!(y.to_bits(), 0.0f64.to_bits());
}

#[test]
fn square_displacement_uses_the_largest_contained_output_square() {
    let basis = basis([10.0, -3.0], [2.0, 0.5]);
    let current = point(4.0, 5.0);
    let raw = basis.displacement(current).expect("finite displacement");
    let square = basis
        .square_displacement(current)
        .expect("finite square displacement");

    assert_bits_eq(raw, [-12.0, 4.0]);
    assert_bits_eq(square, [-4.0, 4.0]);
    assert!(square.horizontal().abs() <= raw.horizontal().abs());
    assert!(square.vertical().abs() <= raw.vertical().abs());
}

#[test]
fn square_displacement_preserves_each_nonzero_quadrant_sign() {
    let basis = basis([0.0, 0.0], [1.0, 1.0]);
    for (current, expected) in [
        ([3.0, 2.0], [2.0, 2.0]),
        ([2.0, 3.0], [2.0, 2.0]),
        ([-3.0, 2.0], [-2.0, 2.0]),
        ([3.0, -2.0], [2.0, -2.0]),
        ([-3.0, -2.0], [-2.0, -2.0]),
        ([3.0, -3.0], [3.0, -3.0]),
    ] {
        assert_bits_eq(
            basis
                .square_displacement(point(current[0], current[1]))
                .expect("finite square displacement"),
            expected,
        );
    }
}

#[test]
fn square_displacement_canonicalizes_axis_zero_to_positive_zero() {
    let basis = basis([0.0, 0.0], [1.0, 1.0]);
    for current in [[0.0, 5.0], [-0.0, -5.0], [4.0, 0.0], [-4.0, -0.0]] {
        assert_bits_eq(
            basis
                .square_displacement(point(current[0], current[1]))
                .expect("finite degenerate displacement"),
            [0.0, 0.0],
        );
    }
}

#[test]
fn square_displacement_is_translation_invariant_and_idempotent() {
    let original = basis([10.0, -3.0], [2.0, 0.5])
        .square_displacement(point(4.0, 5.0))
        .expect("finite original square");
    let translated = basis([20.0, 7.0], [2.0, 0.5])
        .square_displacement(point(14.0, 15.0))
        .expect("finite translated square");
    // Re-capturing the output numbers as a new point is explicit. The
    // displacement type itself is not a point.
    let projected = basis([0.0, 0.0], [1.0, 1.0])
        .square_displacement(point(original.horizontal(), original.vertical()))
        .expect("finite repeated projection");

    assert_bits_eq(original, [-4.0, 4.0]);
    assert_bits_eq(translated, [-4.0, 4.0]);
    assert_bits_eq(projected, [-4.0, 4.0]);
}

#[test]
fn square_displacement_preserves_displacement_failures() {
    let boundary = basis([f64::MAX, -f64::MAX], [1.0, 1.0]);
    assert_eq!(
        PointerPoint::try_host(f64::INFINITY, 0.0),
        Err(PointerDragError::InvalidCoordinate)
    );
    assert_eq!(
        PointerPoint::try_host(f64::NAN, 0.0),
        Err(PointerDragError::InvalidCoordinate)
    );
    assert_eq!(
        boundary.square_displacement(point(-f64::MAX, f64::MAX)),
        Err(PointerDragError::UnrepresentableDisplacement)
    );

    let scaled = basis([0.0, 0.0], [f64::MAX, 1.0]);
    assert_eq!(
        scaled.square_displacement(point(2.0, 1.0)),
        Err(PointerDragError::UnrepresentableDisplacement)
    );
}
