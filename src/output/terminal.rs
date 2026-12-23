use colored::Colorize;
use logscope::report::{Health, ScopeReport};

/// Log lines are untrusted: drop control chars so an embedded ANSI/OSC escape cannot drive the user's terminal.
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

pub fn print(report: &ScopeReport) {
    println!("\n{}", "LogScope Report".bold().underline());
    println!("{} {}", "Path:".bold(), clean(&report.path));
    println!("{} {}", "Total Lines:".bold(), report.total_lines);
    println!(
        "{} {}",
        "Errors:".bold(),
        report.error_count.to_string().red()
    );
    println!(
        "{} {}",
        "Warnings:".bold(),
        report.warn_count.to_string().yellow()
    );
    println!(
        "{} {}",
        "Info:".bold(),
        report.info_count.to_string().cyan()
    );

    let health_colored = match report.health {
        Health::Good => "Good".green().bold(),
        Health::Degraded => "Degraded".yellow().bold(),
        Health::Critical => "Critical".red().bold(),
    };
    println!("{} {}", "Health:".bold(), health_colored);

    if !report.top_errors.is_empty() {
        println!("\n{}", "Top Errors:".bold());
        for e in &report.top_errors {
            println!("  {}", clean(e).dimmed());
        }
    }

    if !report.anomalies.is_empty() {
        println!("\n{}", "Anomalies:".bold());
        for a in &report.anomalies {
            println!("  {}", a.yellow());
        }
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn clean_strips_escape_sequences() {
        assert_eq!(
            clean("ERROR \x1b]0;pwned\x07x\x1b[2Jy\r\n"),
            "ERROR ]0;pwnedx[2Jy"
        );
        assert_eq!(clean("plain ERROR line"), "plain ERROR line");
    }
}
