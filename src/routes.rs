use crate::lenco_api::{
    CreateDirectBankTransferRequest, create_lenco_direct_bank_transfer, get_lenco_banks,
    resolve_lenco_account,
};
use actix_web::{HttpResponse, Responder, get, post, web};
use serde::{Deserialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountResolveQueryParams {
    account_number: String,
    bank_code: String,
}

#[post("/transfer/direct")]
pub async fn direct_bank_transfer_handler(
    transfer_data: web::Json<CreateDirectBankTransferRequest>,
) -> impl Responder {
    let auth_token = std::env::var("LENCO_API").unwrap_or_else(|_| "".to_string());
    match create_lenco_direct_bank_transfer(auth_token.as_str(), &transfer_data.into_inner()).await
    {
        Ok(response_data) => HttpResponse::Ok().json(response_data),
        Err(e) => {
            eprintln!("Error creating direct bank transfer: {:?}", e);
            let status_code = e.status().map(|s| s.as_u16()).unwrap_or(500);
            let error_message =
                serde_json::json!({"status": false, "message": format!("API error: {}", e)});
            HttpResponse::build(
                actix_web::http::StatusCode::from_u16(status_code)
                    .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR),
            )
            .json(error_message)
        }
    }
}

#[get("/banks")]
pub async fn get_banks_handler() -> impl Responder {
    let auth_token = std::env::var("LENCO_API").unwrap_or_else(|_| "".to_string());

    match get_lenco_banks(auth_token.as_str()).await {
        Ok(response_data) => HttpResponse::Ok().json(response_data),
        Err(e) => {
            eprintln!("Error fetching banks: {:?}", e);
            let status_code = e.status().map(|s| s.as_u16()).unwrap_or(500);
            let error_message =
                serde_json::json!({"status": false, "message": format!("API error: {}", e)});
            HttpResponse::build(
                actix_web::http::StatusCode::from_u16(status_code)
                    .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR),
            )
            .json(error_message)
        }
    }
}

#[get("/account/resolve")]
pub async fn resolve_account_handler(
    query: web::Query<AccountResolveQueryParams>,
) -> impl Responder {
    let auth_token = std::env::var("LENCO_API").unwrap_or_else(|_| "".to_string());
    match resolve_lenco_account(auth_token.as_str(), &query.account_number, &query.bank_code).await
    {
        Ok(response_data) => HttpResponse::Ok().json(response_data),
        Err(e) => {
            eprintln!("Error resolving account: {:?}", e);
            let status_code = e.status().map(|s| s.as_u16()).unwrap_or(500);
            let error_message =
                serde_json::json!({"status": false, "message": format!("API error: {}", e)});
            HttpResponse::build(
                actix_web::http::StatusCode::from_u16(status_code)
                    .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR),
            )
            .json(error_message)
        }
    }
}

pub fn config_lenco_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/lenco")
            .service(direct_bank_transfer_handler)
            .service(get_banks_handler)
            .service(resolve_account_handler),
    );
}
