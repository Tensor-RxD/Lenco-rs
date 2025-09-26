# Lenco RS - Rust API Integration

A Rust-based HTTP API server that provides a wrapper around the Lenco banking API. This service offers endpoints for bank transfers, account management, and banking operations using the Actix Web framework.

## Project Structure

```
lenco_rs/
├── src/
│   ├── main.rs           # Application entry point and server setup
│   ├── routes.rs         # HTTP route handlers and endpoint definitions
│   └── lenco_api.rs      # Lenco API client and data structures
├── target/               # Compiled output and build artifacts
├── Cargo.toml           # Project dependencies and configuration
├── Cargo.lock           # Dependency lock file
├── .env.example         # Environment variables template
├── .gitignore           # Git ignore patterns
└── README.md            # Project documentation
```

## Features

- Direct bank transfer functionality
- Bank account resolution
- Bank listing and information retrieval
- CORS-enabled REST API
- Comprehensive error handling
- Structured logging and tracing
- Environment-based configuration

## Dependencies

### Core Framework
- **actix-web**: Web framework for building HTTP APIs
- **actix-cors**: CORS middleware for cross-origin requests

### HTTP Client & Serialization
- **reqwest**: HTTP client for making API requests to Lenco
- **serde**: Serialization and deserialization framework
- **serde_json**: JSON support for serde

### Async Runtime
- **tokio**: Asynchronous runtime for Rust

### Logging & Observability
- **tracing**: Application-level tracing framework
- **tracing-subscriber**: Subscriber implementations for tracing
- **env_logger**: Environment-configurable logging
- **log**: Logging facade

### Utilities
- **chrono**: Date and time handling
- **uuid**: UUID generation and parsing
- **dotenv**: Environment variable loading from .env files

## API Endpoints

### Banking Operations

#### POST /lenco/transfer/direct
Creates a direct bank transfer through the Lenco API.

**Request Body:**
```json
{
  "amount": "1000.00",
  "currency": "NGN",
  "narration": "Transfer description",
  "accountNumber": "1234567890",
  "bankCode": "044",
  "clientReference": "optional-reference"
}
```

#### GET /lenco/banks
Retrieves a list of available banks from the Lenco API.

#### GET /lenco/account/resolve
Resolves bank account details using account number and bank code.

**Query Parameters:**
- `accountNumber`: The account number to resolve
- `bankCode`: The bank code for the account

### Health Check

#### GET /health
Returns server status confirmation.

## Environment Configuration

Create a `.env` file based on `.env.example`:

```env
LENCO_API=your_lenco_api_token_here
```

## Development Setup

1. **Install Rust**: Ensure you have Rust installed on your system
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone and navigate to the project**:
   ```bash
   git clone <repository-url>
   cd lenco_rs
   ```

3. **Set up environment variables**:
   ```bash
   cp .env.example .env
   # Edit .env and add your Lenco API token
   ```

4. **Run the development server**:
   ```bash
   cargo run
   ```

The server will start on `http://0.0.0.0:5000`

## Building for Production

```bash
cargo build --release
```

The optimized binary will be available in `target/release/lenco-rs`

## Project Architecture

### Main Components

- **main.rs**: Sets up the HTTP server, CORS configuration, logging, and application state
- **routes.rs**: Defines HTTP route handlers that process requests and interact with the Lenco API
- **lenco_api.rs**: Contains all Lenco API client functions and data structure definitions

### Error Handling

The application implements comprehensive error handling:
- HTTP status code mapping from Lenco API responses
- Structured error responses in JSON format
- Logging of errors for debugging and monitoring

### CORS Configuration

The server is configured with permissive CORS settings to allow cross-origin requests from web applications.

## API Integration

This service acts as a proxy/wrapper around the Lenco banking API, providing:
- Authentication handling using bearer tokens
- Request/response transformation
- Error standardization
- Logging and monitoring capabilities

## Logging

The application uses structured logging with configurable levels:
- Default log level: `info`
- Override with `RUST_LOG` environment variable
- Includes request/response logging for all HTTP operations

## Contributing

1. Follow Rust coding conventions and best practices
2. Ensure all new endpoints include proper error handling
3. Add appropriate logging for debugging and monitoring
4. Update documentation for any new features or changes

## License

This project is licensed under the terms specified in the repository.