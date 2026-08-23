use clap::{Arg, Command};

pub fn create_login_cmd() -> Command {
    let args = Arg::new("username")
        .short('u')
        .long("username")
        .help("Your username")
        .required(true) // 必填参数
        .num_args(1); // 接收一个值

    Command::new("login")
        .about("Log into the movie management system")
        .arg(args)
}

pub fn create_logout_cmd() -> Command {
    Command::new("logout").about("Log out from the movie management system")
}

pub fn create_list_cmd() -> Command {
    Command::new("list").alias("ls").about("List all movies")
}

pub fn create_add_cmd() -> Command {
    let disc = Arg::new("disc")
        .short('d')
        .long("disc")
        .help("set the movie disc field")
        .required(true)
        .num_args(1);

    let year = Arg::new("year")
        .short('y')
        .long("year")
        .help("set the movie year field")
        .required(true)
        .num_args(1);

    let title = Arg::new("title")
        .short('t')
        .long("title")
        .help("set the movie title field")
        .required(true)
        .num_args(1);

    let remark = Arg::new("remark")
        .short('r')
        .long("remark")
        .help("set the movie remark field")
        .required(false)
        .num_args(1);

    Command::new("add")
        .about("Add a new movie")
        .arg(disc)
        .arg(year)
        .arg(title)
        .arg(remark)
}

pub fn create_delete_cmd() -> Command {
    let id = Arg::new("id")
        .short('i')
        .long("id")
        .help("Movie ID")
        .required(true)
        .num_args(1);
    Command::new("delete")
        .alias("rm")
        .about("Delete a movie by ID")
        .arg(id)
}

pub fn create_update_cmd() -> Command {
    let id = Arg::new("id")
        .short('i')
        .long("id")
        .help("Movie ID")
        .required(true)
        .num_args(1);
    Command::new("update")
        .alias("up")
        .about("Update a movie's attributes")
        .arg(id)
}
