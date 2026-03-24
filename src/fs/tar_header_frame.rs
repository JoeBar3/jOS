#[repr(C, align(512))]
pub struct TarHeaderFrame {
    file_name: [u8; 100],
    file_mode: [u8; 8],
    owner_id: [u8; 8],
    group_id: [u8; 8],
    file_size: [u8; 12],
    modification_time: [u8; 12],
    checksum: [u8; 8],
    type_flag: u8,
    name_linked_file: [u8; 100],
    ustar_indicator: [u8; 6],
    ustar_ver: [u8; 2],
    owner_name: [u8; 32],
    group_name: [u8; 32],
    dev_major_num: [u8; 8],
    dev_minor_num: [u8; 8],
    filename_prefix: [u8; 155],
}

impl TarHeaderFrame {
    pub fn file_type(&self) -> FileType {
        match self.type_flag {
            b'0' => FileType::NormalFile,
            b'1' => FileType::HardLink,
            b'2' => FileType::SymbolicLink,
            b'3' => FileType::CharacterDevice,
            b'4' => FileType::BlockDevice,
            b'5' => FileType::Directory,
            b'6' => FileType::NamedPipe,
            _ => FileType::NormalFile,
        }
    }

    pub fn file_size(&self) -> usize {
        let mut size: usize = 0;
        for byte in self.file_size {
            if byte == 0 || byte == b' ' {
                break;
            }

            if byte < b'0' || byte > b'7' {
                continue;
            }

            size = (size << 3) + (byte - b'0') as usize
        }
        size
    }

    pub fn file_name(&self) -> Result<&str, core::str::Utf8Error> {
        let end = self.file_name.iter().position(|&byte| byte == 0).unwrap_or(self.file_name.len());
        str::from_utf8(&self.file_name[..end])
    }

    pub fn prefix(&self) -> Result<&str, core::str::Utf8Error> {
        let end = self.filename_prefix.iter().position(|&byte| byte == 0).unwrap_or(self.filename_prefix.len());
        str::from_utf8(&self.filename_prefix[..end])
    }

    pub fn raw_name(&self) -> &[u8] {
        &self.file_name
    }
}

#[derive(PartialEq)]
pub enum FileType {
    NormalFile,
    HardLink,
    SymbolicLink,
    CharacterDevice,
    BlockDevice,
    Directory,
    NamedPipe,
}