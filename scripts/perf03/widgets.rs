/// Append-only logical rows. Only pages containing widgets own payload slots.
#[derive(Default)]
struct WidgetRows {
    len: usize,
    pages: Vec<Option<Box<[Option<Block>; Self::PAGE]>>>,
}

impl WidgetRows {
    const PAGE: usize = 16;

    fn empty(len: usize) -> Self {
        Self { len, pages: Vec::new() }
    }

    fn push(&mut self, value: Option<Block>) {
        let row = self.len;
        self.len += 1;
        if let Some(value) = value {
            let index = row / Self::PAGE;
            if index >= self.pages.len() {
                self.pages.resize_with(index + 1, || None);
            }
            let page = self.pages[index].get_or_insert_with(|| {
                Box::new(std::array::from_fn(|_| None))
            });
            page[row % Self::PAGE] = Some(value);
        }
    }

    fn get(&self, row: usize) -> Option<&Option<Block>> {
        if row >= self.len { return None }
        Some(self.pages.get(row / Self::PAGE)
            .and_then(Option::as_ref)
            .map_or(&None, |p| &p[row % Self::PAGE]))
    }

    fn iter(&self) -> impl ExactSizeIterator<Item = &Option<Block>> {
        (0..self.len).map(|row| &self[row])
    }

    fn occupied(&self) -> impl Iterator<Item = (usize, &Block)> {
        self.pages.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?)))
            .flat_map(|(i, p)| p.iter().enumerate().filter_map(move |(j, v)| {
                Some((i * Self::PAGE + j, v.as_ref()?))
            }))
    }
}

impl std::ops::Index<usize> for WidgetRows {
    type Output = Option<Block>;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("widget row index out of bounds")
    }
}

