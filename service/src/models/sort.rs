use super::SortField;

/// `?sort=`: a field, with `-` in front for descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub descending: bool,
}

impl Default for Sort {
    /// Newest first.
    fn default() -> Self {
        Self {
            field: SortField::CreatedAt,
            descending: true,
        }
    }
}

impl Sort {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let (descending, name) = value
            .strip_prefix('-')
            .map_or((false, value), |name| (true, name));
        let field = match name {
            "created_at" => SortField::CreatedAt,
            "order_date" => SortField::OrderDate,
            "number" => SortField::Number,
            _ => return None,
        };
        Some(Self { field, descending })
    }
}
