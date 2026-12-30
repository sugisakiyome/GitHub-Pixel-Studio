//! Native Git bundle generation from a verified contribution plan.
use chrono::{DateTime, FixedOffset, Utc};
use contribution_core::{
    Calendar,
    planner::{CommitPlan, MAX_DAILY_LIMIT, MAX_TOTAL_LIMIT},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Author {
    pub name: String,
    pub email: String,
    pub message: String,
    pub offset_minutes: i32,
    pub hour: u32,
}

#[derive(Debug)]
pub struct GenerationError(String);
impl std::fmt::Display for GenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GenerationError {}
impl From<io::Error> for GenerationError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}
type Result<T> = std::result::Result<T, GenerationError>;

fn invalid(message: &str) -> GenerationError {
    GenerationError(message.into())
}

impl Author {
    fn validate(&self) -> Result<FixedOffset> {
        let valid_identity = |value: &str| {
            !value.is_empty()
                && value.len() <= 254
                && value.trim() == value
                && !value
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '<' | '>'))
        };
        if !valid_identity(&self.name)
            || !valid_identity(&self.email)
            || self.email.chars().any(char::is_whitespace)
            || self.email.matches('@').count() != 1
            || self.email.starts_with('@')
            || self.email.ends_with('@')
        {
            return Err(invalid("Invalid Git author name or email."));
        }
        if self.message.trim().is_empty()
            || self.message.len() > 1024
            || self.message.contains('\0')
            || self.message.contains('\r')
            || self.hour > 23
            || !(-720..=840).contains(&self.offset_minutes)
        {
            return Err(invalid("Invalid commit message, hour or UTC offset."));
        }
        FixedOffset::east_opt(self.offset_minutes * 60)
            .ok_or_else(|| invalid("Invalid timezone offset."))
    }
}

fn schedule(
    plan: &CommitPlan,
    author: &Author,
    now: DateTime<Utc>,
) -> Result<Vec<DateTime<FixedOffset>>> {
    let offset = author.validate()?;
    let calendar = Calendar::new(plan.range).map_err(invalid)?;
    let (Some(start), Some(end)) = (calendar.start(), calendar.end()) else {
        return Err(invalid("A dated plan is required."));
    };
    if plan.schema_version != 1
        || !plan.summary.within_generation_limits
        || !(1..=MAX_TOTAL_LIMIT).contains(&plan.settings.total_limit)
        || !(1..=MAX_DAILY_LIMIT).contains(&plan.settings.daily_limit)
        || plan.days.len() != (end - start).num_days() as usize + 1
        || plan.target.width() != calendar.width()
        || plan.target.height() != calendar.height()
        || plan
            .target
            .pixels()
            .iter()
            .zip(calendar.mask())
            .any(|(level, valid)| !valid && plan.planned_thresholds.target_count(*level) != 0)
        || plan.snapshot_fetched_at > now
    {
        return Err(invalid(
            "Commit plan exceeds generation limits or is invalid.",
        ));
    }
    let mut times = Vec::new();
    for (index, day) in plan.days.iter().enumerate() {
        if day.date != start + chrono::Days::new(index as u64)
            || day.add > plan.settings.daily_limit
            || day.exceeds_daily_limit
            || times.len() + day.add as usize > plan.settings.total_limit as usize
        {
            return Err(invalid("Invalid commit dates or budget."));
        }
        if plan.target.get(
            calendar
                .point_at(day.date)
                .ok_or_else(|| invalid("Invalid date."))?,
        ) != Some(day.target_level)
            || plan.planned_thresholds.target_count(day.target_level) != day.target_count
        {
            return Err(invalid("Commit plan row is inconsistent."));
        }
        let Some(baseline) = day.baseline_count else {
            if day.add != 0
                || day.target_count != 0
                || day.date <= plan.snapshot_fetched_at.date_naive()
                || day.projected_count.is_some()
            {
                return Err(invalid("Missing or invalid baseline contribution count."));
            }
            continue;
        };
        if day.add != plan.settings.blend.additions(baseline, day.target_count)
            || day.date > plan.snapshot_fetched_at.date_naive()
            || day.date > now.date_naive()
            || day.projected_count.is_none()
            || day.projected_count != baseline.checked_add(day.add)
        {
            return Err(invalid("Commit plan row is inconsistent."));
        }
        for second in 0..day.add {
            let time = day
                .date
                .and_hms_opt(author.hour, second / 60, second % 60)
                .ok_or_else(|| invalid("Invalid commit time."))?
                .and_local_timezone(offset)
                .single()
                .ok_or_else(|| invalid("Invalid commit timezone."))?;
            if time > now || time.timestamp() < 0 {
                return Err(invalid("Commit dates must be in the past."));
            }
            times.push(time);
        }
    }
    if times.is_empty() || times.len() as u64 != plan.summary.requested_commits {
        return Err(invalid("Commit plan is empty or total differs."));
    }
    Ok(times)
}

struct Scratch(PathBuf);
impl Scratch {
    fn create(parent: &Path) -> Result<Self> {
        let directory = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        for _ in 0..4 {
            let mut nonce = [0; 16];
            getrandom::getrandom(&mut nonce)
                .map_err(|_| invalid("Temporary directory allocation failed."))?;
            let path = parent.join(format!("gps-{:032x}", u128::from_le_bytes(nonce)));
            match directory.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(invalid("Unable to allocate a fresh repository directory."))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(repo: &Path) -> Command {
    let mut command = Command::new("git");
    #[cfg(windows)]
    command.args(["-c", "core.longpaths=true"]);
    // Git accepts many environment overrides, including paths to existing repos.
    // Discard all inherited Git-specific settings before invoking native Git.
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("GIT_")
        {
            command.env_remove(key);
        }
    }
    command
        .current_dir(repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "")
        .env("GIT_CONFIG_COUNT", "0")
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TOKEN")
        .env("GIT_OPTIONAL_LOCKS", "0");
    command
}
fn run(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    execute(repo, args, |_| Ok(()), Duration::from_secs(120))
}

fn read_pipe(mut pipe: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    pipe.read_to_end(&mut bytes)?;
    Ok(bytes)
}

// Drain both pipes while streaming the import. Reap a stalled child before
// releasing the generation slot or deleting the temporary repository.
fn execute(
    repo: &Path,
    args: &[&str],
    input: impl FnOnce(std::process::ChildStdin) -> io::Result<()> + Send,
    timeout: Duration,
) -> Result<Vec<u8>> {
    let mut child = git(repo)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    let stdin = child.stdin.take().expect("piped stdin");
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || input(stdin));
        let output = scope.spawn(move || read_pipe(stdout));
        let errors = scope.spawn(move || read_pipe(stderr));
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() < timeout => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                result => {
                    let _ = child.kill();
                    let _ = child.wait();
                    result?;
                    return Err(invalid("Git operation timed out."));
                }
            }
        };
        let stderr = errors.join().expect("Git stderr")?;
        if !status.success() {
            return Err(invalid(&format!(
                "Git {} failed: {}",
                args[0],
                String::from_utf8_lossy(&stderr).trim()
            )));
        }
        writer.join().expect("Git input")?;
        Ok(output.join().expect("Git stdout")?)
    })
}

/// Check plan structure and author settings without executing Git or writing files.
pub fn validate_plan(plan: &CommitPlan, author: &Author, now: DateTime<Utc>) -> Result<()> {
    schedule(plan, author, now).map(|_| ())
}

/// Create a temporary isolated repository, verify every commit, and return a portable bundle.
/// The caller must obtain user confirmation and verify the plan against its trusted snapshot.
pub fn generate_bundle(
    plan: &CommitPlan,
    author: &Author,
    now: DateTime<Utc>,
    scratch_parent: &Path,
) -> Result<Vec<u8>> {
    let times = schedule(plan, author, now)?;
    let scratch = Scratch::create(scratch_parent)?;
    let repo = &scratch.0;
    run(repo, &["init", "--initial-branch=main", "--template="])?;
    execute(
        repo,
        &["fast-import", "--quiet", "--done"],
        |stdin| {
            let mut stream = BufWriter::new(stdin);
            for (index, time) in times.iter().enumerate() {
                let identity = format!(
                    "{} <{}> {} {}",
                    author.name,
                    author.email,
                    time.timestamp(),
                    time.format("%z")
                );
                writeln!(
                    stream,
                    "commit refs/heads/main\nmark :{}\nauthor {identity}\ncommitter {identity}\ndata {}",
                    index + 1,
                    author.message.len()
                )?;
                writeln!(stream, "{}", author.message)?;
                if index > 0 {
                    writeln!(stream, "from :{index}")?;
                }
                let content = format!(
                    "GitHub Pixel Studio\nCommit {} of {}\nDate: {}\n",
                    index + 1,
                    times.len(),
                    time.date_naive()
                );
                writeln!(
                    stream,
                    "M 100644 inline artwork.txt\ndata {}\n{content}",
                    content.len()
                )?;
            }
            writeln!(stream, "done")?;
            stream.flush()
        },
        Duration::from_secs(120),
    )?;
    run(repo, &["fsck", "--full", "--strict"])?;
    let log = run(
        repo,
        &[
            "log",
            "--reverse",
            "--format=%an%x00%ae%x00%aI%x00%cn%x00%ce%x00%cI%x00%B%x00",
            "main",
        ],
    )?;
    let text = String::from_utf8(log).map_err(|_| invalid("Git returned non-UTF-8 history."))?;
    let fields: Vec<_> = text.split('\0').collect();
    if fields.len() != times.len() * 7 + 1 {
        return Err(invalid("Generated commit count differs from plan."));
    }
    for (fields, time) in fields.as_chunks::<7>().0.iter().zip(&times) {
        let matches_time = |value: &str| {
            DateTime::parse_from_rfc3339(value)
                .is_ok_and(|parsed| parsed == *time && parsed.offset() == time.offset())
        };
        if fields[0].trim_start_matches('\n') != author.name
            || fields[1] != author.email
            || !matches_time(fields[2])
            || fields[3] != author.name
            || fields[4] != author.email
            || !matches_time(fields[5])
            || fields[6].trim_end_matches('\n') != author.message.trim_end_matches('\n')
        {
            return Err(invalid("Generated commit metadata differs from plan."));
        }
    }
    run(
        repo,
        &["bundle", "create", "artwork.bundle", "main", "HEAD"],
    )?;
    run(repo, &["bundle", "verify", "artwork.bundle"])?;
    Ok(fs::read(repo.join("artwork.bundle"))?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, NaiveDate};
    use contribution_core::{
        Range,
        github::{ContributionDay, ContributionSnapshot, Profile, SnapshotData},
        planner::{ModelKind, PlanSettings, build_plan},
    };
    use pixel_core::{Level, PixelArt};

    fn date(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2024, month, day).unwrap()
    }

    fn now() -> DateTime<Utc> {
        date(12, 31).and_hms_opt(23, 59, 59).unwrap().and_utc()
    }

    fn author() -> Author {
        Author {
            name: "测试 Élodie".into(),
            email: "artist@example.com".into(),
            message: "绘制像素\nSecond line".into(),
            offset_minutes: 330,
            hour: 12,
        }
    }

    fn plan() -> CommitPlan {
        let range = Range::Year(2024);
        let calendar = Calendar::new(range).unwrap();
        let mut art = PixelArt::new(calendar.width(), calendar.height()).unwrap();
        let start = calendar.start().unwrap();
        let end = calendar.end().unwrap();
        art.set(calendar.point_at(date(2, 29)).unwrap(), Level::Medium);
        art.set(calendar.point_at(date(3, 1)).unwrap(), Level::Low);
        let days = (0..366)
            .map(|i| {
                let date = start + chrono::Days::new(i);
                ContributionDay {
                    date,
                    weekday: date.weekday().num_days_from_sunday() as u8,
                    count: 0,
                    level: Level::Empty,
                    color: "#000000".into(),
                }
            })
            .collect();
        let snapshot = ContributionSnapshot::try_from(SnapshotData {
            profile: Profile {
                id: "test".into(),
                login: "test".into(),
                name: None,
                url: String::new(),
                avatar_url: String::new(),
            },
            start,
            end,
            queried_through: end,
            fetched_at: now(),
            reported_total: 0,
            rate_limit: None,
            days,
        })
        .unwrap();
        build_plan(
            &calendar,
            &art,
            &snapshot,
            PlanSettings {
                model: ModelKind::Fixed,
                ..PlanSettings::default()
            },
        )
        .unwrap()
    }

    #[test]
    fn additive_plan_requires_the_full_increment_on_an_existing_day() {
        let mut p = plan();
        p.settings.blend = contribution_core::planner::BlendMode::Additive;
        let row = p
            .days
            .iter_mut()
            .find(|day| day.date == date(2, 29))
            .unwrap();
        row.baseline_count = Some(2);
        row.projected_count = Some(5);
        row.observed_level = Some(Level::Low);
        validate_plan(&p, &author(), now()).unwrap();
        p.settings.blend = contribution_core::planner::BlendMode::Target;
        assert!(validate_plan(&p, &author(), now()).is_err());
    }

    #[test]
    fn stalled_import_is_reaped_and_scratch_is_private() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&scratch.0).unwrap().permissions().mode() & 0o077,
                0
            );
        }
        run(
            &scratch.0,
            &["init", "--initial-branch=main", "--template="],
        )
        .unwrap();
        let error = execute(
            &scratch.0,
            &["fast-import", "--quiet"],
            |stdin| {
                std::thread::sleep(Duration::from_millis(150));
                drop(stdin);
                Ok(())
            },
            Duration::from_millis(30),
        )
        .unwrap_err();
        assert!(error.to_string().contains("timed out"));
        assert!(run(&scratch.0, &["rev-parse", "--verify", "HEAD"]).is_err());
    }

    #[test]
    fn real_bundle_clones_and_preserves_leap_day_identity_and_message() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        let plan = plan();
        let author = author();
        let bundle = generate_bundle(&plan, &author, now(), &scratch.0).unwrap();
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
        fs::write(scratch.0.join("drawing.bundle"), bundle).unwrap();
        run(&scratch.0, &["clone", "drawing.bundle", "cloned"]).unwrap();
        let cloned = scratch.0.join("cloned");
        assert_eq!(
            String::from_utf8(run(&cloned, &["symbolic-ref", "--short", "HEAD"]).unwrap())
                .unwrap()
                .trim(),
            "main"
        );
        assert_eq!(
            String::from_utf8(run(&cloned, &["rev-list", "--count", "HEAD"]).unwrap())
                .unwrap()
                .trim(),
            "4"
        );
        let dates =
            String::from_utf8(run(&cloned, &["log", "--reverse", "--format=%aI", "HEAD"]).unwrap())
                .unwrap();
        assert_eq!(
            dates.lines().collect::<Vec<_>>(),
            [
                "2024-02-29T12:00:00+05:30",
                "2024-02-29T12:00:01+05:30",
                "2024-02-29T12:00:02+05:30",
                "2024-03-01T12:00:00+05:30"
            ]
        );
        let log =
            String::from_utf8(run(&cloned, &["log", "-1", "--format=%an|%ae|%cn|%ce|%B"]).unwrap())
                .unwrap();
        assert!(log.starts_with(
            "测试 Élodie|artist@example.com|测试 Élodie|artist@example.com|绘制像素\nSecond line"
        ));
        run(&cloned, &["fsck", "--full", "--strict"]).unwrap();
    }

    #[test]
    fn malformed_plans_and_author_settings_are_rejected_before_git_writes() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        let mut malformed = plan();
        malformed.days[0].date = date(1, 2);
        assert!(generate_bundle(&malformed, &author(), now(), &scratch.0).is_err());
        let mut malformed = plan();
        malformed.settings.daily_limit = 2;
        assert!(validate_plan(&malformed, &author(), now()).is_err());
        let mut malformed = plan();
        malformed.settings.total_limit = 3;
        assert!(validate_plan(&malformed, &author(), now()).is_err());
        let mut malformed = plan();
        malformed.summary.requested_commits += 1;
        assert!(validate_plan(&malformed, &author(), now()).is_err());
        let mut malformed = plan();
        malformed.days[59].baseline_count = None;
        assert!(validate_plan(&malformed, &author(), now()).is_err());
        let mut invalid_author = author();
        invalid_author.name = "a\ncommitter injected".into();
        assert!(validate_plan(&plan(), &invalid_author, now()).is_err());
        invalid_author = author();
        invalid_author.offset_minutes = 900;
        assert!(validate_plan(&plan(), &invalid_author, now()).is_err());
        invalid_author = author();
        invalid_author.email = "a@b@c".into();
        assert!(validate_plan(&plan(), &invalid_author, now()).is_err());
        assert!(
            validate_plan(
                &plan(),
                &author(),
                date(2, 28).and_hms_opt(0, 0, 0).unwrap().and_utc()
            )
            .is_err()
        );
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
    }

    #[test]
    fn extreme_utc_offsets_keep_the_planned_local_date() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        for (offset, expected) in [(840, "+14:00"), (-720, "-12:00")] {
            let mut author = author();
            author.offset_minutes = offset;
            author.hour = if offset > 0 { 0 } else { 23 };
            let dates = schedule(&plan(), &author, now()).unwrap();
            assert_eq!(dates[0].date_naive(), date(2, 29));
            assert!(dates[0].to_rfc3339().ends_with(expected));
            assert_ne!(dates[0].date_naive(), dates[0].to_utc().date_naive());
            assert!(
                !generate_bundle(&plan(), &author, now(), &scratch.0)
                    .unwrap()
                    .is_empty()
            );
        }
    }

    #[test]
    fn utc_plain_ascii_author_and_message_are_supported() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        let author = Author {
            name: "Pixel Artist".into(),
            email: "artist@example.com".into(),
            message: "Pixel artwork".into(),
            offset_minutes: 0,
            hour: 12,
        };
        assert!(
            !generate_bundle(&plan(), &author, now(), &scratch.0)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn existing_repository_is_untouched_and_repeat_generation_is_deterministic() {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        let root = &scratch.0;
        run(root, &["init", "--initial-branch=main", "--template="]).unwrap();
        fs::write(root.join("keep.txt"), b"unchanged").unwrap();
        run(root, &["add", "keep.txt"]).unwrap();
        run(
            root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.com",
                "commit",
                "-m",
                "original",
            ],
        )
        .unwrap();
        let before = run(root, &["rev-parse", "HEAD"]).unwrap();
        let first = generate_bundle(&plan(), &author(), now(), root).unwrap();
        let second = generate_bundle(&plan(), &author(), now(), root).unwrap();
        assert_eq!(run(root, &["rev-parse", "HEAD"]).unwrap(), before);
        assert_eq!(fs::read(root.join("keep.txt")).unwrap(), b"unchanged");
        fs::write(root.join("first.bundle"), first).unwrap();
        fs::write(root.join("second.bundle"), second).unwrap();
        assert_eq!(
            run(root, &["bundle", "list-heads", "first.bundle"]).unwrap(),
            run(root, &["bundle", "list-heads", "second.bundle"]).unwrap()
        );
    }
}
