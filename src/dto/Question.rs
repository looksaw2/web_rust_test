use std::{error, fmt::Error as FmtError, io::{Error, ErrorKind}, str::FromStr};

use serde::Serialize;

#[derive(Debug,Serialize)]
pub struct Question {
    pub id : QuestionId,
    pub title : String,
    pub content : String,
    pub tags : Option<Vec<String>>,
}
#[derive(Debug,Serialize)]
pub struct QuestionId(pub String);

impl Question {
    pub fn new(
        id : QuestionId,
        title : String,
        content : String,
        tags : Option<Vec<String>>
    ) -> Self {
        Question { id: (id), title: (title), content: (content), tags: (tags) }
    }
}
//实现Question的Display方法
impl std::fmt::Display for Question {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(
            f,
            "{} , title: {} , content : {} ,tags : {:?}",
            self.id , self.title,self.content,self.tags
        )
    }
}
//实现QuestionId的Display方法
impl std::fmt::Display for QuestionId  {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(),std::fmt::Error> {
        write!(
            f,
            "id : {}",
            self.0
        )        
    }
}

//实现FromStr的方法
impl FromStr for QuestionId  {
    type Err = std::io::Error;
    fn from_str(id : &str) -> Result<Self, Self::Err> {
        match id.is_empty() {
            false => Ok(QuestionId(id.to_string())),
            true => Err(
                Error::new(ErrorKind::InvalidInput , "No id provided")
            ),
        }
    }
}