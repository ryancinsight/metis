use super::*;

#[derive(Clone, Copy, Debug)]
enum ResponseFault {
    Sequence,
    Type,
    Truncated,
    Boolean,
    Rejection,
}

#[test]
fn response_faults_invalidate_success_and_stop_further_dispatch() {
    for (fault, expected) in [
        (ResponseFault::Sequence, ErrorCode::SequenceMismatch),
        (ResponseFault::Type, ErrorCode::UnexpectedMessageType),
        (ResponseFault::Truncated, ErrorCode::MalformedPayload),
        (ResponseFault::Boolean, ErrorCode::MalformedPayload),
        (ResponseFault::Rejection, ErrorCode::MalformedPayload),
    ] {
        let (front, mut back) = MemoryTransport::pair();
        let mut executor = ExecutorBuilder::new()
            .worker_threads(1)
            .async_threads(1)
            .build()
            .expect("Moirai executor");
        let server = executor
            .spawn_blocking(move || {
                let mut service = BackendService::new([0x77; 32], SafetyEnvelope::default());
                for request_sequence in 1..=3 {
                    let (header, payload) = back.recv_message().expect("real request");
                    assert_eq!(header.sequence_id, request_sequence);
                    let (mut kind, mut response) = service
                        .handle_request(&header, &payload)
                        .expect("real backend dispatch");
                    let mut response_sequence = header.sequence_id;
                    if request_sequence == 3 {
                        assert_eq!(kind, MessageType::ClinicalCalcResp);
                        match fault {
                            ResponseFault::Sequence => response_sequence += 1,
                            ResponseFault::Type => kind = MessageType::HeartbeatResp,
                            ResponseFault::Truncated => response.truncate(1),
                            // The canonical response stores three 8-byte values before its boolean.
                            ResponseFault::Boolean => response[3 * 8] = 2,
                            ResponseFault::Rejection => {
                                kind = MessageType::ErrorResp;
                                response.truncate(1);
                            }
                        }
                    }
                    back.send_message(kind, response_sequence, &response)
                        .expect("fault boundary");
                }
                // A fourth request would fail this assertion; closure proves the client retires
                // uncertain sessions rather than dispatching against a stale capability.
                assert_eq!(
                    back.recv_message()
                        .expect_err("frontend closes session")
                        .code,
                    ErrorCode::ConnectionClosed
                );
                service
            })
            .expect("admit backend task");
        let mut app = FrontendApp::new(front, 800, 600).expect("presentation");
        app.init(1234, [1; 16]).expect("handshake");
        app.set_inputs(
            "demo",
            patient_mass_kg(60.0),
            drug_concentration_mg_per_ml(2.0),
            MicrogramsPerKilogramMinute::new(0.2),
        )
        .expect("inputs");
        app.submit_calculation().expect("first result");
        assert_result(&app, 0.36, 2);
        let error = app.submit_calculation().expect_err("corrupted response");
        assert_eq!(error.code, expected, "{fault:?}");
        assert_eq!(app.state(), &FormState::Disconnected(error));
        assert_no_result(
            &app,
            &format!("Connection failed [0x{:04X}] - reconnect", expected as u16),
        );
        let error = app.submit_calculation().expect_err("retired session");
        assert_eq!(error.code, ErrorCode::ConnectionClosed);
        assert_eq!(app.state(), &FormState::Disconnected(error));
        assert_no_result(&app, "Connection failed [0x4002] - reconnect");
        let service = server.join().expect("attached task").expect("backend task");
        executor.shutdown().expect("Moirai shutdown");
        service.ledger().verify_chain().expect("audit consistency");
        assert_eq!(
            service
                .ledger()
                .records()
                .iter()
                .map(|record| (record.sequence_id, record.outcome))
                .collect::<Vec<_>>(),
            [(1, None), (2, None), (3, None)]
        );
    }
}
