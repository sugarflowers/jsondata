use anyhow::{Context, Result};
use textreader::TextReader;
use textwriter::TextWriter;
use serde_json::{Value, json};

#[derive(Default, Debug)]
pub struct JsonData {
    pub jsondata: Value,
}


impl JsonData {

    pub fn new() -> JsonData {
        JsonData::default()
    }

    pub fn read(&mut self, file_path: &str) -> Result<&mut Self> {
        let data = TextReader::open(file_path)?.read()?;
        self.jsondata = serde_json::from_str(&data)?;
        Ok(self)
    }

    pub fn save_sjis(&mut self, file_path: &str) -> Result<&mut Self> {
        let jsondata_string = serde_json::to_string_pretty(&self.jsondata)?;
        let mut writer = TextWriter::create(file_path)?;
        writer.write_sjis(&jsondata_string)?;
        Ok(self)
    }

    pub fn save(&mut self, file_path: &str) -> Result<&mut Self> {
        let jsondata_string = serde_json::to_string_pretty(&self.jsondata)?;
        let mut writer = TextWriter::create(file_path)?;
        writer.write(&jsondata_string)?;
        Ok(self)
    }

    pub fn get(&mut self, key: &str) -> Result<Value>{
        Ok(self.jsondata[key].clone())
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.jsondata[key] = value;
    }
}
