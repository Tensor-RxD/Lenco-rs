use reqwest::{Client, Error as ReqwestError};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bank {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionDetails {
    pub account_name: String,
    pub account_number: String,
    pub bank: Bank,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: String,
    pub amount: String,
    pub fee: String,
    pub narration: String,
    #[serde(rename = "type")]
    pub transaction_type: String,
    pub initiated_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub account_id: String,
    pub details: Option<TransactionDetails>,
    pub status: String,
    pub failed_at: Option<String>,
    pub reason_for_failure: Option<String>,
    pub client_reference: Option<String>, // Ensure this field is present for the response
    pub transaction_reference: String,
    pub nip_session_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub total: u64,
    pub page_count: u64,
    pub per_page: u64,
    pub current_page: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoTransactionsData {
    pub transactions: Vec<Transaction>,
    pub meta: Meta,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoTransactionsResponse {
    pub status: bool,
    pub message: String,
    pub data: LencoTransactionsData,
}


pub async fn get_lenco_transactions(auth_token: &str, page: u32) -> Result<LencoTransactionsResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/transactions?page={}", page);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?; // Check for HTTP status errors

    let lenco_response: LencoTransactionsResponse = response.json().await?;

    Ok(lenco_response)
}

// Struct for specific transaction response, reusing the `Transaction` struct for the data field.
#[derive(Debug, Serialize, Deserialize)]
pub struct LencoSpecificTransactionResponse {
    pub status: bool,
    pub message: String,
    pub data: Transaction, // Reusing the existing Transaction struct
}

pub async fn get_lenco_specific_transaction(auth_token: &str, transaction_id: &str) -> Result<LencoSpecificTransactionResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/transaction/{}", transaction_id);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificTransactionResponse = response.json().await?;

    Ok(lenco_response)
}


pub async fn get_lenco_transaction_by_reference(auth_token: &str, client_reference: &str) -> Result<LencoSpecificTransactionResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/transaction-by-reference/{}", client_reference);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificTransactionResponse = response.json().await?;

    Ok(lenco_response)
}


// Struct for the request body when creating a transaction using recipient ID
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTransactionRequest {
    pub amount: String,
    pub currency: String,
    #[serde(rename = "recipientId")]
    pub recipient_id: String,
    pub narration: String,
    #[serde(rename = "type")]
    pub transaction_type: String, // Should be "bank_transfer" for this endpoint
    pub client_reference: Option<String>, // Added client reference for creation
}


pub async fn create_lenco_transaction(auth_token: &str, transaction_data: &CreateTransactionRequest) -> Result<LencoSpecificTransactionResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://api.lenco.co/access/v1/transactions"; // Note the 'api' subdomain

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.post(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .header("content-type", "application/json")
        .json(transaction_data)
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificTransactionResponse = response.json().await?;

    Ok(lenco_response)
}

// NEW: Struct for the request body when creating a direct bank transfer
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDirectBankTransferRequest {
    pub amount: String,
    pub currency: String,
    pub narration: String,
    pub account_number: String,
    pub bank_code: String,
    pub client_reference: Option<String>, // Optional client reference
}


pub async fn create_lenco_direct_bank_transfer(auth_token: &str, transfer_data: &CreateDirectBankTransferRequest) -> Result<LencoSpecificTransactionResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://sandbox.lenco.co/access/v1/transfer"; // Note the 'sandbox' subdomain and '/transfer' endpoint

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.post(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .header("content-type", "application/json")
        .json(transfer_data)
        .send()
        .await?;pub async fn create_lenco_direct_bank_transfer(auth_token: &str, transfer_data: &CreateDirectBankTransferRequest) -> Result<LencoSpecificTransactionResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://sandbox.lenco.co/access/v1/transfer"; // Note the 'sandbox' subdomain and '/transfer' endpoint

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.post(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .header("content-type", "application/json")
        .json(transfer_data)
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificTransactionResponse = response.json().await?;

    Ok(lenco_response)
}

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificTransactionResponse = response.json().await?;

    Ok(lenco_response)
}


#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDetails {
    pub account_name: String,
    pub account_number: String,
    pub account_id: String,
    pub bank_name: String,
    pub bank_code: String,
    pub currency: String,
    pub bvn: Option<String>,
    pub kyc_tier: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoAccountResponse {
    pub status: bool,
    pub message: String,
    pub data: AccountDetails,
}

pub async fn get_lenco_account_details(auth_token: &str) -> Result<LencoAccountResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://api.lenco.co/access/v1/account/id";

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoAccountResponse = response.json().await?;

    Ok(lenco_response)
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountBalanceData {
    pub available_balance: String,
    pub current_balance: String,
    pub currency: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoAccountBalanceResponse {
    pub status: bool,
    pub message: String,
    pub data: AccountBalanceData,
}

pub async fn get_lenco_account_balance(auth_token: &str) -> Result<LencoAccountBalanceResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://api.lenco.co/access/v1/account/id/balance";

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoAccountBalanceResponse = response.json().await?;

    Ok(lenco_response)
}

// Structs for /recipients endpoint (reused for single recipient data)
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipientBank {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipientBankAccount {
    pub account_name: String,
    pub account_number: String,
    pub bank: RecipientBank,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipient {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub bank_account: RecipientBankAccount,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipientMetaData {
    pub total: u64,
    pub page_count: u64,
    pub per_page: u64,
    pub current_page: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoRecipientsResponse {
    pub status: bool,
    pub message: String,
    pub data: Vec<Recipient>,
    pub meta: Option<RecipientMetaData>, // Meta is optional as it's at the same level as data, not inside data
}

pub async fn get_lenco_recipients(auth_token: &str, page: u32) -> Result<LencoRecipientsResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/recipients?page={}", page);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoRecipientsResponse = response.json().await?;

    Ok(lenco_response)
}

// New struct for specific recipient
#[derive(Debug, Serialize, Deserialize)]
pub struct LencoSpecificRecipientResponse {
    pub status: bool,
    pub message: String,
    pub data: Recipient, // Reusing the existing Recipient struct
}


pub async fn get_lenco_specific_recipient(auth_token: &str, recipient_id: &str) -> Result<LencoSpecificRecipientResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/recipient/{}", recipient_id);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificRecipientResponse = response.json().await?;

    Ok(lenco_response)
}

// New struct for creating a recipient
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRecipientRequest {
    pub name: String,
    pub currency: String,
    pub account_number: String,
    pub bank_code: String,
}


pub async fn create_lenco_recipient(auth_token: &str, recipient_data: &CreateRecipientRequest) -> Result<LencoSpecificRecipientResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://api.lenco.co/access/v1/recipients";

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.post(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .header("content-type", "application/json")
        .json(recipient_data)
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoSpecificRecipientResponse = response.json().await?;

    Ok(lenco_response)
}

// Struct for a single bank from the /banks endpoint
#[derive(Debug, Serialize, Deserialize)]
pub struct BankDetails {
    pub code: String,
    pub name: String,
}

// Struct for the response from the /banks endpoint
#[derive(Debug, Serialize, Deserialize)]
pub struct LencoBanksResponse {
    pub status: bool,
    pub message: String,
    pub data: Vec<BankDetails>,
}

pub async fn get_lenco_banks(auth_token: &str) -> Result<LencoBanksResponse, ReqwestError> {
    let client = Client::new();
    let url = "https://api.lenco.co/access/v1/banks";

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoBanksResponse = response.json().await?;

    Ok(lenco_response)
}

// New structs for account resolution
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountResolveData {
    pub account_name: String,
    pub account_number: String,
    pub bank: Bank, // Reusing the existing Bank struct
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LencoAccountResolveResponse {
    pub status: bool,
    pub message: String,
    pub data: AccountResolveData,
}

pub async fn resolve_lenco_account(auth_token: &str, account_number: &str, bank_code: &str) -> Result<LencoAccountResolveResponse, ReqwestError> {
    let client = Client::new();
    let url = format!("https://api.lenco.co/access/v1/resolve?accountNumber={}&bankCode={}", account_number, bank_code);

    let bearer_token = format!("Bearer {}", auth_token);

    let response = client.get(url)
        .header("Authorization", bearer_token)
        .header("accept", "application/json")
        .send()
        .await?;

    response.error_for_status_ref()?;

    let lenco_response: LencoAccountResolveResponse = response.json().await?;

    Ok(lenco_response)
}

