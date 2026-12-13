use super::{AffineTransform, trace};

#[test]
fn affine_rank_rejects_exactly_dependent_rows() {
    let _trace = trace();
    // Each column has the same bottom/top ratio, exactly a signed power of two.
    let cases = tracing::info_span!("arrange").in_scope(|| {
        [
            [0.1, 0.1, 0.1, 0.1],
            [0.1, -0.2, 0.7, -1.4],
            [1.1, 2.2, -0.3, -0.6],
            [0.1 * 2.0_f64.powi(500), 0.2, 0.7, 1.4 * 2.0_f64.powi(-500)],
            [-0.0, 0.0, 1.0, -2.0],
        ]
    });
    for [a, b, c, d] in cases {
        let result = tracing::info_span!("act", a, b, c, d)
            .in_scope(|| AffineTransform::new(a, b, c, d, 0.0, 0.0));
        tracing::info_span!("assert").in_scope(|| {
            let error = result.expect_err("rank one");
            assert_eq!(error.code, metis_core::error::ErrorCode::RenderFailure);
        });
    }
}
