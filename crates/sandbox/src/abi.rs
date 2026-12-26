#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Errno {
    Success = 0,
    BadDescriptor = 8,
    Exists = 20,
    Fault = 21,
    FileTooBig = 22,
    Invalid = 28,
    IsDirectory = 31,
    TooManyFiles = 33,
    NameTooLong = 37,
    NotFound = 44,
    NotDirectory = 54,
    NotEmpty = 55,
    NotASocket = 57,
    NotSupported = 58,
    NotPermitted = 63,
    BrokenPipe = 64,
    CannotSeek = 70,
    NotCapable = 76,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Kind {
    Directory = 3,
    File = 4,
}

pub(crate) mod right {
    pub(crate) const READ: u64 = 1 << 1;
    pub(crate) const SEEK: u64 = 1 << 2;
    pub(crate) const TELL: u64 = 1 << 5;
    pub(crate) const WRITE: u64 = 1 << 6;
    pub(crate) const EVERY: u64 = (1 << 30) - 1;
}

pub(crate) mod opening {
    pub(crate) const CREATE: u32 = 1;
    pub(crate) const DIRECTORY: u32 = 1 << 1;
    pub(crate) const EXCLUSIVE: u32 = 1 << 2;
    pub(crate) const TRUNCATE: u32 = 1 << 3;
}

pub(crate) const APPEND: u32 = 1;

pub(crate) mod clock {
    pub(crate) const WALL: u32 = 0;
    pub(crate) const STEADY: u32 = 1;
    pub(crate) const PROCESS: u32 = 2;
    pub(crate) const THREAD: u32 = 3;
    pub(crate) const ABSOLUTE: u16 = 1;
}

pub(crate) mod event {
    pub(crate) const CLOCK: u8 = 0;
    pub(crate) const READ: u8 = 1;
    pub(crate) const WRITE: u8 = 2;
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Record<const SIZE: usize>([u8; SIZE]);

impl<const SIZE: usize> Record<SIZE> {
    pub(crate) const fn new() -> Self {
        Self([0; SIZE])
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }

    pub(crate) fn with<const AT: usize, const BYTES: usize>(mut self, value: [u8; BYTES]) -> Self {
        const { assert!(AT.is_multiple_of(BYTES) && AT + BYTES <= SIZE, "a field lies across its record") };
        if let Some(field) = self.0.get_mut(AT..AT + BYTES) {
            field.copy_from_slice(&value);
        }
        self
    }

    pub(crate) fn field<const AT: usize, const BYTES: usize>(&self) -> [u8; BYTES] {
        const { assert!(AT.is_multiple_of(BYTES) && AT + BYTES <= SIZE, "a field lies across its record") };
        self.0.get(AT..AT + BYTES).and_then(|field| field.try_into().ok()).unwrap_or([0; BYTES])
    }
}

pub(crate) type Vector = Record<8>;
pub(crate) type Preopened = Record<8>;
pub(crate) type DescriptorStatus = Record<24>;
pub(crate) type FileStatus = Record<64>;
pub(crate) type DirectoryEntry = Record<24>;
pub(crate) type Subscription = Record<48>;
pub(crate) type Event = Record<32>;

pub(crate) fn descriptor_status(append: bool, rights: u64, inherited: u64, kind: Kind) -> DescriptorStatus {
    DescriptorStatus::new()
        .with::<0, _>([kind as u8])
        .with::<2, _>(u16::from(append).to_le_bytes())
        .with::<8, _>(rights.to_le_bytes())
        .with::<16, _>(inherited.to_le_bytes())
}

pub(crate) fn file_status(node: u64, kind: Kind, size: u64) -> FileStatus {
    FileStatus::new()
        .with::<8, _>(node.to_le_bytes())
        .with::<16, _>([kind as u8])
        .with::<24, _>(1_u64.to_le_bytes())
        .with::<32, _>(size.to_le_bytes())
}

pub(crate) fn directory_entry(next: u64, node: u64, name_length: u32, kind: Kind) -> DirectoryEntry {
    DirectoryEntry::new()
        .with::<0, _>(next.to_le_bytes())
        .with::<8, _>(node.to_le_bytes())
        .with::<16, _>(name_length.to_le_bytes())
        .with::<20, _>([kind as u8])
}

pub(crate) fn occurred(user_data: [u8; 8], error: Errno, kind: u8) -> Event {
    Event::new().with::<0, _>(user_data).with::<8, _>((error as u16).to_le_bytes()).with::<10, _>([kind])
}
