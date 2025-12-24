use std::fs;
use tectonic::latex_to_pdf;

pub fn generate_pdf_from_latex(latex_content: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pdf_data = latex_to_pdf(latex_content)?;
    
    fs::write(output_path, pdf_data)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_generate_pdf_from_latex() {
        let latex_content = r#"
\documentclass{article}
\begin{document}
Hello, world from test!
\end{document}
"#;
        
        let output_path = "test_output.pdf";
        
        let result = generate_pdf_from_latex(latex_content, output_path);
        
        assert!(result.is_ok());
        
        assert!(fs::metadata(output_path).is_ok());
        
        let _ = fs::remove_file(output_path);
    }
}
