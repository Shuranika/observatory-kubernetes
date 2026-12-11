use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::time::sleep;
use uuid::Uuid;

#[tokio::test]
async fn test_full_observatory_booking_flow() {
    let client = Client::new();
    let gateway = "http://localhost:8080";
    let suffix = Uuid::new_v4().to_string()[..8].to_string();

    // 1. Регистрация пользователя
    let reg_res: Value = client
        .post(format!("{gateway}/api/auth/register"))
        .json(&json!({
            "email": format!("astro_{suffix}@utm.md"),
            "password": "secret_password",
            "role": "researcher"
        }))
        .send()
        .await
        .expect("Auth service unreachable")
        .json()
        .await
        .unwrap();

    let token = reg_res["token"].as_str().expect("JWT token missing");
    let user_id = reg_res["user_id"].as_str().expect("user_id missing");

    // 2. Добавление небесного объекта
    let cel_res: Value = client
        .post(format!("{gateway}/api/celestial/objects"))
        .json(&json!({
            "name": format!("Orion Nebula M42-{suffix}"),
            "object_type": "Nebula",
            "coordinates": "RA 05h 35m 17s | Dec -05° 23′ 28″",
            "min_aperture_mm": 150
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let object_id = cel_res["id"].as_str().unwrap();

    // 3. Добавление телескопа
    let tel_res: Value = client
        .post(format!("{gateway}/api/telescopes/telescopes"))
        .json(&json!({
            "name": format!("Celestron EdgeHD-{suffix}"),
            "aperture_mm": 280
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let telescope_id = tel_res["id"].as_str().unwrap();

    // 4. Установка ясной погоды в куполе Dome-A
    let dome = format!("Dome-{suffix}");
    let weather_status = client
        .post(format!("{gateway}/api/weather/weather"))
        .json(&json!({
            "dome_location": dome,
            "cloud_cover_percent": 15,
            "seeing_index": 9
        }))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(weather_status.as_u16(), 200);

    // 5. Оформление брони через booking-service
    let booking_resp = client
        .post(format!("{gateway}/api/bookings/bookings"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "telescope_id": telescope_id,
            "celestial_object_id": object_id,
            "dome_location": dome,
            "scheduled_at": "2026-12-15T22:00:00Z"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(booking_resp.status().as_u16(), 201);

    let mut notif_list: Vec<Value> = Vec::new();
    for _ in 0..15 {
        sleep(Duration::from_millis(200)).await;
        notif_list = client
            .get(format!("{gateway}/api/notifications/notifications/{user_id}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();

        if !notif_list.is_empty() {
            break;
        }
    }

    assert!(
        !notif_list.is_empty(),
        "Expected notification for user_id={user_id} from RabbitMQ consumer, got empty list"
    );
}