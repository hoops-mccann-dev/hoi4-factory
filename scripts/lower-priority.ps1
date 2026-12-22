# Sets the process with the given Windows pid and every process below it to the given priority class (heavy-slot.sh
# calls it for every take). Never touches a process outside that tree, or one of the maintainer's programs.
param([Parameter(Mandatory = $true)][int]$RootPid, [ValidateSet('Normal', 'BelowNormal')][string]$Priority = 'BelowNormal')
$from = if ($Priority -eq 'Normal') { 'BelowNormal', 'Idle' } else { 'Normal', 'Idle' }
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
    if ("$($proc.PriorityClass)" -in $from) { $proc.PriorityClass = $Priority; $n++ }
  } catch { }
}
Write-Output "set $Priority on $n of $($todo.Count) processes under pid $RootPid"
