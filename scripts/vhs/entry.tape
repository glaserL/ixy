Require I
Set Shell zsh
Set FontSize 20
Env IXY_LOG "log.json"

Set TypingSpeed 0.0001
# Setup Assumes it's not long after 20:00 UTC
Hide
#Type "cp examples/log.json ."
Type `echo "[]" > log.json`
Enter
Type `I did work:project1 --from 09:00 --until 10:30`
Enter
Type `I did break --from 10:30 --until 10:40`
Enter
Type `I did work:project2 --from 10:45 --until 12:30`
Enter
Type `I did exercise --from 13:30 --until 14:00`
Enter
Type `I did work:project1 --from 14:30 --until 16:00`
Enter
Type `I did work:prospecting --from 16:15 --until 17:00`
Enter
Type `I did dinner --from 17:00 --until 18:00`
Enter
Type "clear"
Enter
Show

Set TypingSpeed 0.1
# Run Demo
Type "I status"
Sleep 1
Enter
Sleep 1
Type "I do try-ixy"
Enter
Sleep 1
Type "I status"
Enter
Sleep 1
Type "I end"
Enter
Sleep 1
Type "I log"
Enter
Sleep 5

