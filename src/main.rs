use std::process::Command;
use std::{
    io,
    fs,
    env::current_dir,
};

fn main() -> io::Result<()> {
    let mut whoami = Command::new("whoami");
    let output = whoami.output()?;
    let u = str::from_utf8(&output.stdout).unwrap();

    if u.trim() == "root" {
        // sudo, am done.
        println!("Can't run makepkg as root.");
        return Ok(())
    }

    let mut git = Command::new("git");
    let git_pull = git.arg("pull");

    let mut makepkg = Command::new("makepkg");

    let root = current_dir()?;
    println!("cwd: {}", root.to_str().unwrap());

    for c in fs::read_dir(&root).expect("Things to work.") {
        match c {
            Ok(item) => {
                if item.path().is_dir() {
                    let path = root.join(item.path());
                    let meta = fs::metadata(&path)?;

                    println!("-----> {}", item.path().to_str().unwrap());
                    git_pull.current_dir(item.path());

                    println!("-----> git pull");
                    git_pull.status().expect("All is well");

                    let new_meta = fs::metadata(&path)?;
                    if new_meta.modified()? == meta.modified()? {
                        println!();
                        println!();
                        continue;
                    }

                    println!();
                    println!("-----> makepkg");
                    makepkg.current_dir(item.path());
                    makepkg.status().expect("All is well");
                    
                    println!();
                    println!();
                    println!();
                }

            },
            Err(e) => println!("{:?}", e)
        }
    }

    println!();
    println!("Dirs in which to run: sudo pacman -U {{new package file}}");

    Ok(())
}
