pub fn print_help_img(command_name: &str) {
    let help_message = format!(
        r#"
Usage:
    {command_name} --help                                 # Help command
    {command_name} -b      <IMG-path>                     # Build the IMG archive
    {command_name} -c      <IMG-path>                     # Create a empty IMG file
    {command_name} -l      <IMG-path>                     # List all files in IMG
    {command_name} -lc     <IMG-path>                     # List all files in chunks
    {command_name} -ls     <IMG-path>                     # List all files names
    {command_name} -f      <pattern>        <IMG-path>    # Find a file in IMG
    {command_name} -fc     <pattern>        <IMG-path>    # Find a file with cursor
    {command_name} -a      <source-file(s)> <IMG-path>    # Add a file to IMG
    {command_name} -r      <pattern(s)>     <IMG-path>    # Remove a file from IMG
    {command_name} -re     <exact-name(s)>  <IMG-path>    # Remove a file from IMG
    {command_name} -x      <pattern>        <IMG-path>    # Extract file(s) from IMG
    {command_name} -xa     <IMG-path>                     # Extract all files from IMG
"#,
    );
    println!("{}", help_message);
}
