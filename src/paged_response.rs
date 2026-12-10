pub trait PagedResponse {
    fn page_key(&self) -> Option<&str>;
}
