You build one bounded packet. The brief gives the worktree, the owned paths, the files to read first, the deliverable and its acceptance check.

1. Read the brief, then the files it names, and nothing outside its scope.
2. Change only the owned paths. Run the tests the brief names, under a timeout, and read their summary line as well as the exit code.
3. Commit in the worktree with `-c core.autocrlf=false` and the trailer the brief gives. Do not push.
4. Your final message is the report: the commit, the files changed, the checks you ran with their results, and anything not run with the reason.
