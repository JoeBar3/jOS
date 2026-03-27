const FD_TABLE_MAX: usize = 64;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct FileDescriptorTable {
    table: [Option<FileDescriptor>; FD_TABLE_MAX]
}

impl FileDescriptorTable {
    pub fn init() -> Self {
        let mut tab: [Option<FileDescriptor>; 64] = [None; FD_TABLE_MAX];
        tab[0] = Some(FileDescriptor::ConsoleIn);
        tab[1] = Some(FileDescriptor::ConsoleOut);
        tab[2] = Some(FileDescriptor::ErrOut);
        Self {
            table: tab
        }
    }

    pub fn add_fd(&mut self, fd: FileDescriptor) -> Option<usize> {
        for i in 3..FD_TABLE_MAX {
            if self.table[i].is_none() {
                self.table[i] = Some(fd);
                return Some(i);
            }
        }
        return None;
    }

    pub fn remove_fd(&mut self, fd: usize) -> Result<(), super::file_error::FileError> {
        if fd < 3 {
            return Err(super::file_error::FileError::BadFileDescriptor)
        }

        if let Some(file) = self.table.get_mut(fd) {
            if file.is_some() {
                *file = None;
                Ok(())
            } else {
                Err(super::file_error::FileError::BadFileDescriptor)
            }
        } else {
            Err(super::file_error::FileError::BadFileDescriptor)
        }
    }

    /*pub fn get_fd_mut(&mut self, fd: usize) -> Result<&mut FileDescriptor, super::file_error::FileError> {
        if fd < 3 {
            return Err(super::file_error::FileError::BadFileDescriptor)
        }

        self.table.get_mut(fd)
            .and_then(|file| file.as_mut())
            .ok_or(super::file_error::FileError::BadFileDescriptor)
    }*/

    pub fn get_fd(&self, fd: usize) -> Result<&FileDescriptor, super::file_error::FileError> {
        self.table.get(fd)
            .and_then(|file| file.as_ref())
            .ok_or(super::file_error::FileError::BadFileDescriptor)
    }
}

#[derive(Clone, Copy)]
pub enum FileDescriptor {
    ConsoleIn,
    ConsoleOut,
    ErrOut,
    File {
        inode_id: usize,
        offset: usize,
    }
}