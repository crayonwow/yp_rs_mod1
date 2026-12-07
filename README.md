Module1
Сборка:
`cargo build -r --all`

converter:
вызов с файлом:
`./target/release/module1 {PATH_TO_FILE} {TYPE_IN} {TYPE_OUT}`

вызов с пайплайном:
`echo {PATH_TO_FILE} | ./target/release/module1 {TYPE_IN} {TYPE_OUT}`

PATH_TO_FILE - путь до файла с транзакциями
TYPE_IN - формат исходного файла
TYPE_OUT - формат выходного файла

comparer:
`./target/release/comparer {PATH_A} {PATH_A}`
PATH_A,PATH_B - файлы для сравнения
Форматы файлов определяются по расширению. Допустимые расширения: csv, txt, bin.

PS
llm usage - docstrings, комменты, коснультация, типовой рефакторинг, форматирование, редактура
