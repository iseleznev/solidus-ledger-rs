/// One entry of the timestamp index, exactly as it lies in the index file.
///
/// The layout is fixed rather than left to the compiler. Rust makes no
/// promise about field order in an ordinary struct and is free to reorder
/// fields to save space, so a struct read back from a file must state its
/// layout explicitly — otherwise the format on disk is whatever that
/// build of that compiler happened to choose, and a later build may read
/// the two fields the other way round.
#[repr(C)]
pub struct TimestampIndexEntry {
    pub timestamp_ns: u64,
    pub ls_offset: u64,
}

impl TimestampIndexEntry {
    pub const SIZE: usize = std::mem::size_of::<Self>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_size() {
        assert_eq!(TimestampIndexEntry::SIZE, 16);
        assert_eq!(std::mem::size_of::<TimestampIndexEntry>(), 16);
    }

    #[test]
    fn layout_offsets() {
        assert_eq!(std::mem::offset_of!(TimestampIndexEntry, timestamp_ns), 0);
        assert_eq!(std::mem::offset_of!(TimestampIndexEntry, ls_offset), 8);
    }
}