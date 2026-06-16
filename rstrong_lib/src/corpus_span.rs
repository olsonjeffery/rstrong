pub type CodeUnit = usize;
pub type Extent = (Location, Location);

#[derive(Clone, Copy, Default, Debug, PartialEq, PartialOrd, Eq, Hash, Ord)]
pub struct Location {
    pub line: usize,
    pub col: usize,
    pub abs: usize,
}

#[derive(Default, Copy, Clone, Debug, PartialEq, PartialOrd, Eq, Hash, Ord)]
pub struct CorpusSpan {
    pub code_unit: CodeUnit,
    pub extent: Extent,
}

impl CorpusSpan {
    pub fn new(code_unit: CodeUnit, extent: Extent) -> Self {
        CorpusSpan { code_unit, extent }
    }
    pub fn get_code_unit(&self) -> &CodeUnit {
        &self.code_unit
    }
    pub fn get_extent(&self) -> &Extent {
        &self.extent
    }
}
