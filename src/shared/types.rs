#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    pub name: String,
    pub href: Option<String>,
    pub children: Option<Vec<MenuItem>>,
}
pub struct Cateogry {}
