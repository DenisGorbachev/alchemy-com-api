pub trait PagedRequest {
    fn page_key(&self) -> Option<&str>;

    fn set_page_key(&mut self, page_key: String);
}
