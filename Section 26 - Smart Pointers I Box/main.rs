use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::any::Any;

#[derive(Debug)]
struct Transformation_Error_Emoji;

impl Display for Transformation_Error_Emoji
{
    fn fmt(&self, formatter:&mut Formatter<'_>) -> fmt::Result
    {
        write!(formatter, "EMOJI FOUND!: TRANSFORMATION ERROR!")
    }
}

impl Error for Transformation_Error_Emoji { }

#[derive(Debug)]
struct Transformation_Error_EmptyString;

impl Display for Transformation_Error_EmptyString
{
    fn fmt(&self, formatter:&mut Formatter<'_>) -> fmt::Result
    {
        write!(formatter, "EMPTY STRING!: TRANSFORMATION ERROR!")
    }
}

impl Error for Transformation_Error_EmptyString { }


trait TextTransformer
{
    // Required method
    fn transform(&self, s: String) -> Result<String, Box<dyn Error>>;
}



#[derive(Debug)]
struct WhitespaceTransformer
{
    start: bool,
    end:   bool,
}


impl TextTransformer for WhitespaceTransformer
{
    fn transform(&self, s: String) -> Result<String, Box<dyn Error>>
    {
        if s.is_empty() { return return Err(Box::new(Transformation_Error_EmptyString)); }
        if s.contains('🍕') { return Err(Box::new(Transformation_Error_Emoji)); }
        
        if self.start && self.end 
        {
            if s.trim().is_empty() { return Err(Box::new(Transformation_Error_EmptyString)); }
            else { return Ok(s.trim().to_string()); }
        }
        else if self.start && !self.end
        {
            if s.trim_start().is_empty() { return Err(Box::new(Transformation_Error_EmptyString)); }
            else { return Ok(s.trim_start().to_string()); }
        }
        else if !self.start && self.end
        {
            if s.trim_end().is_empty() { return Err(Box::new(Transformation_Error_EmptyString)); }
            else { return Ok(s.trim_end().to_string()); }
        }
        else
        {
            return Ok(s);
        }
        
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case
{
    Uppercase,
    Lowercase,
}

struct CaseTransformer
{
    case: Case,
}

impl TextTransformer for CaseTransformer
{
    fn transform(&self, s: String) -> Result<String, Box<dyn Error>>
    {
        if s.is_empty()     { return return Err(Box::new(Transformation_Error_EmptyString)); }
        if s.contains('🍕') { return Err(Box::new(Transformation_Error_Emoji)); }
        if !s.is_ascii()    { return Err(Box::new(Transformation_Error_Emoji)); }
        
        if self.case == Case::Uppercase
        {
            return Ok(s.to_uppercase());
        }
        else
        {
            return Ok(s.to_lowercase());
        }
    }
}

fn apply_transformations(s: String, v: Vec<Box<dyn TextTransformer>>) -> Vec<String>
{

    let mut ans = Vec::new();
    for obj in v.into_iter()
    {
        match obj.transform(s.clone())
        {
            Ok(StringNEW)   => {
                                    println!("Transformation Successful!");
                                    ans.push(StringNEW);
                                }
            
            Err(e)          => {   
                                    println!("Error Encountered {e}");
                                    println!("Skipping Current transformation");
                                    continue;
                                }
        }
    }
    ans
}
    
    
// MAIN PROGRAM
fn main() 
{
    // let text = String::from("  homer simpson  ");
    // let text = String::from("  data  🍕  ");
    let text = String::from("    ");
    
    let pipeline: Vec<Box<dyn TextTransformer>> = vec![
                                                        Box::new(WhitespaceTransformer {
                                                            start: true,
                                                            end: true,
                                                        }),
                                                        Box::new(CaseTransformer {
                                                            case: Case::Uppercase,
                                                        }),
                                                    ];
 
    let transformed_text = apply_transformations(text, pipeline);
    println!("Output: {transformed_text:?}");
    
}