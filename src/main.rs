use nix::unistd::{ForkResult, fork};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("parent process start: PID={}", std::process::id());

    // fork() is unsafe
    match unsafe { fork() }? {
        ForkResult::Parent { child } => {
            // parent process's code
            println!("parent: creat child process {}", child);
        }

        ForkResult::Child => {
            // child process
            println!("child: I'm a new process! PID = {}", std::process::id());
            std::process::exit(0);
        }
    }

    Ok(())
}
