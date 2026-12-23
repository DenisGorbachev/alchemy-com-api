use crate::{ComputeUnits, GetAssetTransfersRequest, GetAssetTransfersResponse, Key, Network, PagesError, RateLimits, RetryPolicy, RpcErrorObject, RpcMethod, RpcRequest, RpcResponse, TokensByAddressRequest, TokensByAddressResponse, pages};
use core::num::NonZeroU32;
use core::time::Duration;
use derive_more::{From, Into};
use errgonomic::{handle, handle_bool, handle_opt, handle_opt_take};
use futures::Stream;
use governor::InsufficientCapacity;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue, InvalidHeaderValue};
use reqwest::{Client as HttpClient, Error as HttpError, Request, Response, StatusCode};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Error as JsonError;
use serde_json::value::RawValue;
use std::borrow::Cow;
use thiserror::Error;
use tokio::time::sleep;
use url::{ParseError, Url};
use url_macro::url;

#[derive(From, Into, Debug)]
pub struct Client {
    pub inner: HttpClient,
    pub base: Url,
    pub limits: RateLimits,
    pub retry: RetryPolicy,
}

impl Client {
    pub fn new(key: impl Into<Key>) -> Result<Self, ClientNewError> {
        use ClientNewError::*;
        let client = handle!(Self::try_from(key.into()), TryFromFailed);
        Ok(client)
    }

    pub fn url(&self, subdomain: &str, path: &str) -> Result<Url, ClientUrlError> {
        use ClientUrlError::*;
        let domain = handle_opt!(self.base.host_str(), HostNotFound);
        let host = format!("{subdomain}.{domain}");
        let mut url = self.base.clone();
        handle!(url.set_host(Some(&host)), SetHostFailed, host);
        url.set_path(path);
        Ok(url)
    }

    pub async fn send(&self, compute_units: ComputeUnits, request: &Request) -> Result<Response, ClientSendError> {
        use ClientSendError::*;
        let mut retries = 0u32;
        loop {
            let attempt = handle_opt!(request.try_clone(), TryCloneNotFound);
            handle!(
                self.limits
                    .compute_units
                    .until_n_ready(compute_units.0)
                    .await,
                UntilNReadyFailed
            );
            let response = handle!(self.inner.execute(attempt).await, ExecuteFailed);
            if response.status() != StatusCode::TOO_MANY_REQUESTS {
                return Ok(response);
            }
            handle_bool!(retries >= self.retry.retries_max, RetriesFailed, retries, body: handle!(response.text().await, TextFailed));
            sleep(self.retry.backoff(retries)).await;
            // SAFETY: `retries` is below `retries_max`, so it is below `u32::MAX`.
            retries = retries.saturating_add(1);
        }
    }

    pub async fn text(&self, compute_units: ComputeUnits, request: &Request) -> Result<(StatusCode, String), ClientTextError> {
        use ClientTextError::*;
        let response = handle!(self.send(compute_units, request).await, SendFailed);
        let status = response.status();
        let body = handle!(response.text().await, TextFailed, status);
        Ok((status, body))
    }

    pub async fn rpc<P, R>(&self, network: &Network, method: &RpcMethod<'_>, params: &P) -> Result<R, ClientRpcError>
    where
        P: Serialize,
        R: DeserializeOwned,
    {
        use ClientRpcError::*;
        let url = handle!(self.url(network.as_str(), "/v2"), UrlFailed);
        let payload = RpcRequest {
            jsonrpc: Cow::Borrowed("2.0"),
            id: Cow::Owned(1),
            method: Cow::Borrowed(method.name.as_ref()),
            params: Cow::Borrowed(&params),
        };
        let request = handle!(self.inner.post(url).json(&payload).build(), BuildFailed);
        let (status, body) = handle!(self.text(method.compute_units, &request).await, TextFailed);
        let mut response = handle!(serde_json::from_str::<RpcResponse>(&body), ResponseFromStrFailed, status, body);
        handle_opt_take!(response.error, ResponseInvalid, error, status);
        handle_bool!(!status.is_success(), StatusInvalid, status, body);
        let result = handle_opt!(response.result, ResultNotFound, body);
        let result = result.as_deref().map_or("null", RawValue::get);
        let result = handle!(serde_json::from_str::<R>(result), ResultFromStrFailed, body);
        Ok(result)
    }

    pub async fn get_asset_transfers(&self, network: &Network, request: &GetAssetTransfersRequest<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>) -> Result<GetAssetTransfersResponse, ClientGetAssetTransfersError> {
        use ClientGetAssetTransfersError::*;
        let response = handle!(
            self.rpc(network, &RpcMethod::ALCHEMY_GET_ASSET_TRANSFERS, &(request,))
                .await,
            RpcFailed
        );
        Ok(response)
    }

    pub fn get_asset_transfers_pages<'r>(&self, network: &Network, request: GetAssetTransfersRequest<'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r>) -> impl Stream<Item = Result<GetAssetTransfersResponse, PagesError<GetAssetTransfersRequest<'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r, 'r>, ClientGetAssetTransfersError>>> {
        pages(request, move |request| async move {
            let result = self.get_asset_transfers(network, &request).await;
            (request, result)
        })
    }

    pub async fn tokens_by_address(&self, request: &TokensByAddressRequest<'_, '_, '_, '_, '_, '_, '_>) -> Result<TokensByAddressResponse, ClientTokensByAddressError> {
        use ClientTokensByAddressError::*;
        let url = handle!(self.url("api", "/data/v1/assets/tokens/by-address"), UrlFailed);
        let request = handle!(self.inner.post(url).json(request).build(), BuildFailed);
        let (status, body) = handle!(self.text(ComputeUnits(NonZeroU32::MIN), &request).await, TextFailed);
        handle_bool!(!status.is_success(), StatusInvalid, status, body);
        let response = handle!(serde_json::from_str::<TokensByAddressResponse>(&body), ResponseFromStrFailed, body);
        Ok(response)
    }

    pub fn tokens_by_address_pages<'r>(&self, request: TokensByAddressRequest<'r, 'r, 'r, 'r, 'r, 'r, 'r>) -> impl Stream<Item = Result<TokensByAddressResponse, PagesError<TokensByAddressRequest<'r, 'r, 'r, 'r, 'r, 'r, 'r>, ClientTokensByAddressError>>> {
        pages(request, move |request| async move {
            let result = self.tokens_by_address(&request).await;
            (request, result)
        })
    }
}

impl From<HttpClient> for Client {
    fn from(inner: HttpClient) -> Self {
        Self {
            inner,
            base: url!("https://g.alchemy.com"),
            limits: RateLimits::default(),
            retry: RetryPolicy::default(),
        }
    }
}

impl TryFrom<Key> for Client {
    type Error = TryFromKeyForClientError;

    fn try_from(key: Key) -> Result<Self, Self::Error> {
        use TryFromKeyForClientError::*;
        let authorization = SecretString::from(format!("Bearer {}", key.expose_secret()));
        let mut authorization = handle!(HeaderValue::try_from(authorization.expose_secret()), HeaderValueTryFromFailed, key);
        authorization.set_sensitive(true);
        let headers = HeaderMap::from_iter([(AUTHORIZATION, authorization)]);
        let builder = HttpClient::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .https_only(true);
        let inner = handle!(builder.build(), BuildFailed, key);
        Ok(Self::from(inner))
    }
}

#[derive(Error, Debug)]
pub enum ClientNewError {
    #[error("failed to convert key into client")]
    TryFromFailed { source: TryFromKeyForClientError },
}

#[derive(Error, Debug)]
pub enum TryFromKeyForClientError {
    #[error("failed to convert key into an authorization header value")]
    HeaderValueTryFromFailed { source: InvalidHeaderValue, key: Key },
    #[error("failed to build HTTP client")]
    BuildFailed { source: HttpError, key: Key },
}

#[derive(Error, Debug)]
pub enum ClientUrlError {
    #[error("base URL has no host")]
    HostNotFound {},
    #[error("failed to set URL host to '{host}'")]
    SetHostFailed { source: ParseError, host: String },
}

#[derive(Error, Debug)]
pub enum ClientSendError {
    #[error("request body can't be cloned for retries")]
    TryCloneNotFound {},
    #[error("request costs more compute units than rate limit allows")]
    UntilNReadyFailed { source: InsufficientCapacity },
    #[error("failed to execute request")]
    ExecuteFailed { source: HttpError },
    #[error("failed to read rate-limited response")]
    TextFailed { source: HttpError },
    #[error("request is still rate-limited after {retries} retries")]
    RetriesFailed { retries: u32, body: String },
}

#[derive(Error, Debug)]
pub enum ClientTextError {
    #[error("failed to send request")]
    SendFailed { source: ClientSendError },
    #[error("failed to read response with status {status}")]
    TextFailed { source: HttpError, status: StatusCode },
}

#[derive(Error, Debug)]
pub enum ClientRpcError {
    #[error("failed to construct JSON-RPC URL")]
    UrlFailed { source: ClientUrlError },
    #[error("failed to build JSON-RPC request")]
    BuildFailed { source: HttpError },
    #[error("failed to get JSON-RPC response")]
    TextFailed { source: ClientTextError },
    #[error("failed to parse JSON-RPC response with status {status}")]
    ResponseFromStrFailed { source: JsonError, status: StatusCode, body: String },
    #[error("JSON-RPC error {code} with status {status}: '{message}'", code = error.code, message = error.message)]
    ResponseInvalid { error: RpcErrorObject, status: StatusCode },
    #[error("JSON-RPC response has status {status}")]
    StatusInvalid { status: StatusCode, body: String },
    #[error("JSON-RPC response has neither result nor error")]
    ResultNotFound { body: String },
    #[error("failed to parse JSON-RPC result")]
    ResultFromStrFailed { source: JsonError, body: String },
}

#[derive(Error, Debug)]
pub enum ClientGetAssetTransfersError {
    #[error("failed to call `alchemy_getAssetTransfers`")]
    RpcFailed { source: ClientRpcError },
}

#[derive(Error, Debug)]
pub enum ClientTokensByAddressError {
    #[error("failed to construct Tokens By Address URL")]
    UrlFailed { source: ClientUrlError },
    #[error("failed to build Tokens By Address request")]
    BuildFailed { source: HttpError },
    #[error("failed to get Tokens By Address response")]
    TextFailed { source: ClientTextError },
    #[error("Tokens By Address response has status {status}")]
    StatusInvalid { status: StatusCode, body: String },
    #[error("failed to parse Tokens By Address response")]
    ResponseFromStrFailed { source: JsonError, body: String },
}
