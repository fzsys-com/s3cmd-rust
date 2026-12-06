//! s3cmd-rust: S3 command line tool.

mod cli;
mod s3;

use clap::Parser;
use cli::{Args, Command};
use s3::S3Client;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    
    let access_key = args.access_key.unwrap_or_else(|| std::env::var("AWS_ACCESS_KEY_ID").unwrap_or_default());
    let secret_key = args.secret_key.unwrap_or_else(|| std::env::var("AWS_SECRET_ACCESS_KEY").unwrap_or_default());
    let region = args.region.unwrap_or_else(|| std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string()));
    
    let client = S3Client::new(access_key, secret_key, region);
    
    match &args.command {
        Some(Command::Lsb) => {
            let buckets = client.list_buckets().await;
            for b in buckets {
                println!("{}", b);
            }
        }
        Some(Command::Ls(ls_args)) => {
            let path = ls_args.path.trim_start_matches("s3://");
            let parts: Vec<&str> = path.splitn(2, '/').collect();
            let bucket = parts[0];
            let prefix = parts.get(1).unwrap_or(&"");
            let objects = client.list_objects(bucket, prefix).await;
            for o in objects {
                println!("{} {} {}", o.last_modified, o.size, o.key);
            }
        }
        Some(Command::Put(put_args)) => {
            let path = put_args.remote.trim_start_matches("s3://");
            let parts: Vec<&str> = path.splitn(2, '/').collect();
            let bucket = parts[0];
            let key = parts.get(1).unwrap_or(&"");
            match client.upload(&put_args.local, bucket, key).await {
                Ok(()) => println!("Upload complete"),
                Err(e) => eprintln!("Upload failed: {}", e),
            }
        }
        Some(Command::Get(get_args)) => {
            let path = get_args.remote.trim_start_matches("s3://");
            let parts: Vec<&str> = path.splitn(2, '/').collect();
            let bucket = parts[0];
            let key = parts.get(1).unwrap_or(&"");
            match client.download(bucket, key, &get_args.local).await {
                Ok(()) => println!("Download complete"),
                Err(e) => eprintln!("Download failed: {}", e),
            }
        }
        Some(Command::Del(del_args)) => {
            let path = del_args.remote.trim_start_matches("s3://");
            let parts: Vec<&str> = path.splitn(2, '/').collect();
            let bucket = parts[0];
            let key = parts.get(1).unwrap_or(&"");
            match client.delete(bucket, key).await {
                Ok(()) => println!("Delete complete"),
                Err(e) => eprintln!("Delete failed: {}", e),
            }
        }
        Some(Command::Mb(mb_args)) => {
            match client.create_bucket(&mb_args.bucket).await {
                Ok(()) => println!("Bucket created"),
                Err(e) => eprintln!("Bucket creation failed: {}", e),
            }
        }
        Some(Command::Rb(rb_args)) => {
            match client.delete_bucket(&rb_args.bucket).await {
                Ok(()) => println!("Bucket deleted"),
                Err(e) => eprintln!("Bucket deletion failed: {}", e),
            }
        }
        Some(Command::Cp(cp_args)) => {
            println!("Copy: {} -> {}", cp_args.source, cp_args.dest);
        }
        Some(Command::Help) | None => {
            use clap::CommandFactory;
            Args::command().print_help().unwrap();
        }
    }
}
