use sentinel_scan::{cache, cli, config, console, discover, osv, output, scan, update};
use std::time::Instant;

fn main() {
    console::enable_utf8();
    update::cleanup_old_exe();
    let started = Instant::now();
    let opts = cli::parse();
    let cfg = config::load(&opts.root);
    console::set_no_emoji(opts.no_emoji || cfg.no_emoji);
    cache::init(!opts.no_cache);
    let quiet = opts.json || opts.sarif;

    let mut ignore_dirs = cfg.ignore_dirs.clone();
    ignore_dirs.extend(discover::load_sentinelignore(&opts.root));
    ignore_dirs.extend(opts.ignore_dirs.iter().cloned());

    let projects = discover::discover_projects(&opts.root, opts.max_depth, &ignore_dirs);
    if projects.is_empty() {
        if !quiet { println!("{}No supported projects found in {}.", console::e("🔍 "), opts.root.display()); }
        return;
    }
    if !quiet {
        println!("{}Sentinel: scanning {} project(s) in {}...", console::e("🛡️  "), projects.len(), opts.root.display());
    }

    let upd_handle = (!quiet && cfg.check_updates).then(|| std::thread::spawn(update::fetch_latest_tag));
    let mut out = scan::run(&opts.root, &projects, &cfg);
    if !out.report.is_empty()
        && let Err(e) = osv::attach_cves(&mut out.report)
    {
        eprintln!("sentinel: {e}");
        out.osv_err = true;
    }
    let latest_tag = upd_handle.and_then(|h| h.join().ok().flatten());
    cache::flush();

    let has_cve = !out.lock_vulns.is_empty() || out.report.values().flatten().any(|p| !p.cves.is_empty());
    let has_major = out.report.values().flatten().any(|p| p.kind == "MAJOR");
    output::render(&opts, &out.report, &out.lock_vulns, started.elapsed().as_secs_f64());
    if !quiet { update::maybe_print_notice(latest_tag); }

    if out.osv_err || (opts.fail_on_cve && has_cve) || (opts.fail_on_major && has_major) || out.denied_lic {
        std::process::exit(1);
    }
}
