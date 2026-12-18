use super::*;

fn result_mac(sequence: u64, request: &[u8], response: &ClinicalCalcResponsePayload) -> [u8; 32] {
    let mut bytes = b"METIS-CALCULATION-RESULT-1".to_vec();
    bytes.extend_from_slice(&(MessageType::ClinicalCalcReq as u16).to_be_bytes());
    bytes.extend_from_slice(&sequence.to_be_bytes());
    bytes.extend_from_slice(
        &u32::try_from(request.len())
            .expect("fixture length")
            .to_be_bytes(),
    );
    bytes.extend_from_slice(request);
    bytes.extend_from_slice(&response.audit_sequence_id.to_be_bytes());
    bytes.extend_from_slice(&response.rate_ml_hr.value().to_be_bytes());
    bytes.extend_from_slice(&response.drug_rate_mg_hr.value().to_be_bytes());
    bytes.push(u8::from(response.is_pediatric));
    hmac_sha256(&[7; 32], &bytes)
}

#[test]
fn result_mac_binds_request_sequence_patient_and_every_result_field() {
    let (mut service, _) = service();
    let mut request = request(handshake(&mut service, [1; 16]));
    let bytes = request.encode().expect("request");
    let (kind, result) = service
        .handle_request(&header(MessageType::ClinicalCalcReq, 2, &bytes), &bytes)
        .expect("dispatch");
    assert_eq!(kind, MessageType::ClinicalCalcResp);
    let response = ClinicalCalcResponsePayload::decode(&result).expect("response");
    assert_eq!(response.result_signature, result_mac(2, &bytes, &response));
    assert_ne!(response.result_signature, result_mac(3, &bytes, &response));
    request.patient_id = "different-patient".to_owned();
    assert_ne!(
        response.result_signature,
        result_mac(2, &request.encode().expect("request"), &response)
    );
    let mut changed = response.clone();
    changed.is_pediatric = !changed.is_pediatric;
    assert_ne!(response.result_signature, result_mac(2, &bytes, &changed));
    changed = response.clone();
    changed.audit_sequence_id += 1;
    assert_ne!(response.result_signature, result_mac(2, &bytes, &changed));
    changed = response.clone();
    changed.rate_ml_hr = metis_core::units::MillilitersPerHour::new(1.0);
    assert_ne!(response.result_signature, result_mac(2, &bytes, &changed));
    changed = response.clone();
    changed.drug_rate_mg_hr = metis_core::units::MilligramsPerHour::new(1.0);
    assert_ne!(response.result_signature, result_mac(2, &bytes, &changed));
}
