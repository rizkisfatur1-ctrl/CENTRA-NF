// Abstract Syntax Tree definitions for CENTRA-NF

// Each division as explicit node types

#[derive(Debug, PartialEq)]
pub struct Program {
    pub identification: Option<Identification>,
    pub environment: Option<Environment>,
    pub data: Option<Data>,
    pub procedure: Option<Procedure>,
}

#[derive(Debug, PartialEq)]
pub struct Identification {
    pub entries: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct Environment {
    pub entries: Vec<EnvironmentEntry>,
}

#[derive(Debug, PartialEq)]
pub struct EnvironmentEntry {
    pub key: String,
    pub value: String,
}

#[derive(Debug, PartialEq)]
pub struct Data {
    pub entries: Vec<DataEntry>,
}

#[derive(Debug, PartialEq)]
pub struct DataEntry {
    pub name: String,
    pub data_type: DataType,
}

#[derive(Debug, PartialEq)]
pub enum DataType {
    VideoMp4,
    ImageJpg,
    FinancialDecimal,
}

#[derive(Debug, PartialEq)]
pub struct Procedure {
    pub statements: Vec<String>,
}
