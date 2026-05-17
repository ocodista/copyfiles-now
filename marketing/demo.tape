Output marketing/demo.gif
Set Shell "bash"
Set FontSize 18
Set Width 1400
Set Height 900
Set Padding 20
Set TypingSpeed 35ms

Type "# LEFT: copyfiles  |  RIGHT: copyfiles-now"
Enter
Sleep 500ms
Type "tmux new-session -d -s copyfiles-now-demo 'bash bench/startup.sh'"
Enter
Type "tmux split-window -t copyfiles-now-demo -h 'bash bench/memory.sh'"
Enter
Type "tmux attach-session -t copyfiles-now-demo"
Enter
Sleep 8s
