# Sets the process with the given Windows pid and every process below it to BelowNormal priority, so that the
# maintainer's own programs (Chrome, the Claude app) get the CPU first when they ask. Lowering stops nothing.
# Used by heavy-slot.sh for every taken job. Never touches a process that is not in the tree of the given pid.
param([Parameter(Mandatory = $true)][int]$RootPid)
$skip = 'chrome', 'claude', 'Discord', 'explorer', 'dwm', 'System', 'msedge', 'firefox'
$all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
$todo = New-Object System.Collections.Generic.List[int]
$todo.Add($RootPid)
for ($i = 0; $i -lt $todo.Count; $i++) {
  $p = $todo[$i]
  foreach ($c in $all) { if ($c.ParentProcessId -eq $p -and $c.ProcessId -ne $p -and -not $todo.Contains([int]$c.ProcessId)) { $todo.Add([int]$c.ProcessId) } }
}
$n = 0
foreach ($id in $todo) {
  try {
    $proc = Get-Process -Id $id -ErrorAction Stop
    if ($skip -contains $proc.ProcessName) { continue }
    if ($proc.PriorityClass -eq 'Normal') { $proc.PriorityClass = 'BelowNormal'; $n++ }
  } catch { }
}
Write-Output "lowered $n of $($todo.Count) processes under pid $RootPid"
