// This is a rust file for a serveruse std::net::TcpListener;
/////////////////////////////////////////////////////////////////

use std::{
    fs,
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
    path::Path,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}
/* Code From Textbook */
/*
fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "pages/web_page_1.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "pages/404.html")
    };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();

    let response =
        format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}
*/

/*Code Needed to get images to work..... I'm stubborn and want my pages connected*/
///////////////////  Had to Scrap this too because it couldn't handle pages. //////////////////////

/*
fn handle_connection(mut stream: TcpStream) {
    // All Same
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    println!("Request: {}", request_line);

    // DIFFERENT! Extract the path from the request line, e.g. "GET /foo.html HTTP/1.1"
    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/");

    // All Same
    let (status_line, file_path) = if request_line.starts_with("GET /images/") {
        // DIFFERENT! Request is for an image
        let rel_path = request_line.split_whitespace().nth(1).unwrap();
        let full_path = format!(".{}", rel_path); // "./images/spongebob.jpg"
        if Path::new(&full_path).exists() {
            ("HTTP/1.1 200 OK", full_path)
        } else {
            ("HTTP/1.1 404 NOT FOUND", "pages/404.html".to_string())
        } // Code handles images
    // Same code as before. Modified "else" statement to "else if" statements to handle multiple pages
    // ... Because I'm stubborn
    } else if request_line.starts_with("GET / HTTP/1.1") {
        ("HTTP/1.1 200 OK", "pages/web_page_1.html".to_string())
    } else if request_line.starts_with("GET /web_page_2.html") {
        ("HTTP/1.1 200 OK", "pages/web_page_2.html".to_string())
    } else {
        ("HTTP/1.1 404 NOT FOUND", "pages/404.html".to_string())
    };

    // DIFFERENT! Pick proper content type. Supports changes for images.
    let content_type = match Path::new(&file_path).extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => "text/plain",
    };

    // Back to kinda the same. Read file as bytes (works for both images & HTML)
    let contents = fs::read(&file_path).unwrap_or_else(|_| b"File not found".to_vec());

    // Back to the same
    let response = format!(
        "{status_line}\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\n\r\n",
        contents.len()
    );

    // Same. Added code for images.
    stream.write_all(response.as_bytes()).unwrap();
    stream.write_all(&contents).unwrap();
}
*/
///////////////////////  Final Version Works   //////////////////////////////////////

fn handle_connection(mut stream: TcpStream) {
    use std::io::{BufRead, Write};      //Added to allow interpretting webpage clicks

    // All Same
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();
    println!("Request: {}", request_line);

    // DIFFERENT! Used for extracting path. Parse only the path portion from the request
    ///////////////////////// Needed to Allow Messaging //////////////////////////////
    let full_path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let mut path = full_path;
    let mut msg = String::new();

    if let Some(idx) = full_path.find('?') {
        path = &full_path[..idx];
        msg = full_path[idx + 1..].to_string();  // capture everything after '?'
    }
    ///////////////////////// Needed to Allow Messaging //////////////////////////////

    // Same, with modified if/else statements to accomodate multiple pages
    // Figures out what file to serve. Image, html. ETC ----- I wanted spongebob to appear when hovering. I'm stubborn.
    let (status_line, file_path) = if path.starts_with("/images/") {
        let full_path = format!(".{}", path);
        if Path::new(&full_path).exists() {
            ("HTTP/1.1 200 OK", full_path)
        } else {
            ("HTTP/1.1 404 NOT FOUND", "pages/404.html".to_string())
        }
    // Handles multiple webpages when buttons pressed
    } else if path == "/" {
        ("HTTP/1.1 200 OK", "pages/web_page_1.html".to_string())

    } else if path == "/web_page_2.html" {
        ("HTTP/1.1 200 OK", "pages/web_page_2.html".to_string())

    } else if path == "/web_page_3.html" {
        ("HTTP/1.1 200 OK", "pages/web_page_3.html".to_string())

    } else {
        println!("→ Unknown path '{}', sending 404", path);
        ("HTTP/1.1 404 NOT FOUND", "pages/404.html".to_string())
    };// Print Statemetns used when debuggin

    println!("→ Loading file: {}", file_path);

    // DIFFERENT! Pick proper content type. Supports changes for images.
    let content_type = match Path::new(&file_path)
        .extension()
        .and_then(|e| e.to_str()) {
        Some("html") => "text/html",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => "text/plain",
    };

    // Same-ish. Load the file.
    let contents = if file_path.ends_with(".html") {
    // HTML files: read as text (so we can inject {{message}})
    let mut html = fs::read_to_string(&file_path).unwrap_or_else(|_| "File not found".to_string());
    // handles message. (There's probably a way easier way to do this, but this worked)
    if msg.starts_with("message=") {
        let val = msg.trim_start_matches("message=").replace("%20", " ");
        html = html.replace("{{message}}", &val);
    }
    // Convert back to bytes for sending message
    html.into_bytes()
    } else {
        // Images or other binary: read raw bytes. Handles images 
        // (EASILY the most annoying part of my stubbornness)
        fs::read(&file_path).unwrap_or_else(|_| b"File not found".to_vec())
    };

    // Same-ish. Send response
    let response = format!(
        "{status_line}\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\n\r\n",
        contents.len()
    );

    stream.write_all(response.as_bytes()).unwrap();
    stream.write_all(&contents).unwrap();
}

