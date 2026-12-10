use crate::{PagedRequest, PagedResponse};
use core::fmt::Debug;
use errgonomic::{handle, handle_bool};
use futures::{Stream, stream};
use std::collections::BTreeSet;
use std::error::Error;
use thiserror::Error;

pub fn pages<Req, Res, E, Fut>(request: Req, fetch: impl FnMut(Req) -> Fut) -> impl Stream<Item = Result<Res, PagesError<Req, E>>>
where
    Req: PagedRequest + Debug,
    Res: PagedResponse,
    E: Error,
    Fut: Future<Output = (Req, Result<Res, E>)>,
{
    let seen = request
        .page_key()
        .map(ToOwned::to_owned)
        .into_iter()
        .collect::<BTreeSet<_>>();
    stream::try_unfold(Some((request, fetch, seen)), async |state| {
        use PagesError::*;
        let Some((request, mut fetch, mut seen)) = state else {
            return Ok(None);
        };
        let (mut request, result) = fetch(request).await;
        let response = handle!(result, FetchFailed, request);
        let state = match response.page_key() {
            Some(page_key) if !page_key.is_empty() => {
                let is_new = seen.insert(page_key.to_owned());
                handle_bool!(!is_new, PageKeyInvalid, page_key: page_key.to_owned());
                request.set_page_key(page_key.to_owned());
                Some((request, fetch, seen))
            }
            _ => None,
        };
        Ok(Some((response, state)))
    })
}

#[derive(Error, Debug)]
pub enum PagesError<Req: Debug, E: Error> {
    #[error("failed to fetch a page")]
    FetchFailed { source: E, request: Req },
    #[error("response repeats page key '{page_key}'")]
    PageKeyInvalid { page_key: String },
}
