//! Command-line interface for the Kyo DEX Integration library

use clap::{Parser, Subcommand};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

use kyo_dex_integrate::{SwapClient, DexType, types::PoolConfig};

#[derive(Parser)]
#[command(name = "kyo-dex-cli")]
#[command(about = "A CLI tool for executing DEX swaps on Solana")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Execute a single-hop swap
    Swap {
        /// RPC URL for Solana cluster
        #[arg(long, default_value = "https://api.mainnet-beta.solana.com")]
        rpc_url: String,
        /// Input token mint address
        #[arg(long)]
        input_mint: String,
        /// Output token mint address
        #[arg(long)]
        output_mint: String,
        /// Amount to swap (in token units)
        #[arg(long)]
        amount: u64,
        /// DEX to use for the swap
        #[arg(long, value_enum)]
        dex: DexType,
        /// Slippage tolerance in basis points (default: 50 = 0.5%)
        #[arg(long, default_value = "50")]
        slippage: u16,
    },
    /// Find the best route for a swap
    Route {
        /// RPC URL for Solana cluster
        #[arg(long, default_value = "https://api.mainnet-beta.solana.com")]
        rpc_url: String,
        /// Input token mint address
        #[arg(long)]
        input_mint: String,
        /// Output token mint address
        #[arg(long)]
        output_mint: String,
        /// Amount to swap (in token units)
        #[arg(long)]
        amount: u64,
    },
    /// Get token information
    TokenInfo {
        /// RPC URL for Solana cluster
        #[arg(long, default_value = "https://api.mainnet-beta.solana.com")]
        rpc_url: String,
        /// Token mint address
        #[arg(long)]
        mint: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Swap {
            rpc_url,
            input_mint,
            output_mint,
            amount,
            dex,
            slippage,
        } => {
            println!("Executing swap on {}...", format!("{:?}", dex));
            println!("Input: {} {}", amount, input_mint);
            println!("Output: {}", output_mint);
            println!("Slippage: {} bps", slippage);

            let client = SwapClient::new(&rpc_url);
            let input_mint_pubkey = Pubkey::from_str(&input_mint)?;
            let output_mint_pubkey = Pubkey::from_str(&output_mint)?;

            // This is a placeholder - in a real implementation, you would need
            // to provide actual token accounts and pool configurations
            println!("Note: This is a placeholder implementation. Actual swap execution requires proper token accounts and pool configurations.");
        }
        Commands::Route {
            rpc_url,
            input_mint,
            output_mint,
            amount,
        } => {
            println!("Finding best route...");
            println!("Input: {} {}", amount, input_mint);
            println!("Output: {}", output_mint);

            let client = SwapClient::new(&rpc_url);
            let input_mint_pubkey = Pubkey::from_str(&input_mint)?;
            let output_mint_pubkey = Pubkey::from_str(&output_mint)?;

            let route = client.find_best_route(input_mint_pubkey, output_mint_pubkey, amount).await?;
            println!("Best route found:");
            println!("  Path: {:?}", route.path);
            println!("  DEXes: {:?}", route.dexes);
            println!("  Expected output: {}", route.total_amount_out);
        }
        Commands::TokenInfo { rpc_url, mint } => {
            println!("Getting token information for {}...", mint);

            let client = SwapClient::new(&rpc_url);
            let mint_pubkey = Pubkey::from_str(&mint)?;

            let token_info = client.get_token_info(mint_pubkey).await?;
            println!("Token Information:");
            println!("  Symbol: {}", token_info.symbol);
            println!("  Name: {}", token_info.name);
            println!("  Decimals: {}", token_info.decimals);
            println!("  Mint: {}", token_info.mint);
        }
    }

    Ok(())
}
