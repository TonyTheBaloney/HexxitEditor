use std::{fs::{File, OpenOptions}, io::{self, BufRead, Read}};

pub struct FileEditor {
    file_path: String,
    file: File
}

impl FileEditor {
    pub fn new(file_path: &str) -> Result<Self, io::Error> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(file_path)?;
        
        Ok(FileEditor {
            file_path: file_path.to_string(),
            file,
        })
    }

    pub fn open(path: impl AsRef<std::path::Path>) -> io::Result<Self> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&path)?;
        
        Ok(FileEditor {
            file_path: path.as_ref().to_string_lossy().to_string(),
            file,
        })
    }

    pub fn read_bytes(&self) -> io::Result<Vec<u8>> {
        let reader: io::BufReader<&File> = io::BufReader::new(&self.file);
        let bytes: io::Bytes<io::BufReader<&File>> = reader.bytes();
        Ok(bytes.collect::<Result<_, _>>()?)
    }

    pub fn scroll(&mut self, _lines: isize) {

        // Implement scrolling logic here
    }




}
