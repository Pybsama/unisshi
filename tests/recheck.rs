use std::fs;
use std::process::{self, Command};

#[test]
fn recheck_ignores_surrounding_whitespace_in_both_items() {
	let home = std::env::temp_dir().join(format!("unisshi-recheck-{}", process::id()));
	fs::create_dir(&home).unwrap();
	let diary = home.join("diary");
	fs::create_dir(&diary).unwrap();
	fs::write(
		diary.join("template.json"),
		r#"{"checks":[{"item":"  Drink water  ","expected":true,"prompt":"Hydrated?"}]}"#,
	)
	.unwrap();

	let today = chrono::Local::now().format("%Y-%m-%d");
	let report = diary.join(format!("{today}.md"));
	fs::write(
		&report,
		"## Checks\n[ ] \tDrink water \n\n## Thoughts\nKeep me.\n",
	)
	.unwrap();
	let answer = home.join("answer");
	fs::write(&answer, "y\n").unwrap();

	let output = Command::new(env!("CARGO_BIN_EXE_unisshi"))
		.env("HOME", &home)
		.arg("recheck")
		.stdin(fs::File::open(answer).unwrap())
		.output()
		.unwrap();
	let updated = fs::read_to_string(report).unwrap();
	fs::remove_dir_all(home).unwrap();

	assert!(
		output.status.success(),
		"{}",
		String::from_utf8_lossy(&output.stderr)
	);
	assert_eq!(
		updated,
		"## Checks\nAll checks covered.\n\n## Thoughts\nKeep me.\n"
	);
}
