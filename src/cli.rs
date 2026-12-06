
use clap::Parser;

#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "s3cmd-rust",
    version,
    about = "S3 command line tool — port of s3cmd (Python)"
)]
pub struct Args {
    /// AWS access key
    #[arg(short, long)]
    pub access_key: Option<String>,

    /// AWS secret key
    #[arg(short, long)]
    pub secret_key: Option<String>,

    /// AWS region
    #[arg(long)]
    pub region: Option<String>,

    /// Subcommand
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, Parser)]
pub enum Command {
    /// List buckets
    Lsb,
    /// List objects in bucket
    Ls(LsArgs),
    /// Upload file
    Put(PutArgs),
    /// Download file
    Get(GetArgs),
    /// Delete file
    Del(DelArgs),
    /// Create bucket
    Mb(MbArgs),
    /// Remove bucket
    Rb(RbArgs),
    /// Copy object
    Cp(CpArgs),
    /// Help
    Help,
}

#[derive(Debug, Clone, Parser)]
pub struct LsArgs {
    /// Bucket path (s3://bucket/path)
    pub path: String,
}

#[derive(Debug, Clone, Parser)]
pub struct PutArgs {
    /// Local file
    pub local: String,
    /// S3 destination (s3://bucket/key)
    pub remote: String,
}

#[derive(Debug, Clone, Parser)]
pub struct GetArgs {
    /// S3 source (s3://bucket/key)
    pub remote: String,
    /// Local destination
    pub local: String,
}

#[derive(Debug, Clone, Parser)]
pub struct DelArgs {
    /// S3 path (s3://bucket/key)
    pub remote: String,
}

#[derive(Debug, Clone, Parser)]
pub struct MbArgs {
    /// Bucket name
    pub bucket: String,
}

#[derive(Debug, Clone, Parser)]
pub struct RbArgs {
    /// Bucket name
    pub bucket: String,
}

#[derive(Debug, Clone, Parser)]
pub struct CpArgs {
    /// Source (s3:// or local)
    pub source: String,
    /// Destination (s3:// or local)
    pub dest: String,
}
