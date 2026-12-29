# Teacher guide

## Before the first class

1. Download AirQuiz from the [releases page](https://github.com/salahmed-ctrlz/AirQuiz/releases/latest) and install it.
2. Open it. Write a quiz, or import one you have (Excel, CSV, Moodle, GIFT, Aiken).
3. Try it with your own phone on the network you will use. School Wi-Fi sometimes blocks phones from reaching your computer, and it is better to find out today. [Networking](NETWORKING.md) has the alternatives.

### The warning on first start

AirQuiz is not code-signed yet, so your computer does not recognise its maker.

- **Windows:** choose **More info**, then **Run anyway**. If the firewall asks, allow AirQuiz on private and public networks, or phones cannot connect.
- **macOS:** try to open it once, then go to System Settings, Privacy & Security, and choose **Open Anyway**.

## Running an exam

1. Choose **Not shared** at the top right, pick your network, and choose **Share on …**.
2. On your quiz, choose **Start session**. Set the time, and what to ask people for when they join, such as their group.
3. Open the projector view. The class scans the code, or types the address and the six digits.
4. When everyone is in, start. Each person gets their own paper.
5. Watch the answer sheet fill in. You can add time for everyone or for one person, pause, or choose **End for everyone**. At zero, the exam ends by itself.
6. Choose **Release results** when you want people to see their marks. The report has the rest.

Right and wrong answers stay hidden on your screen until you ask for them, since it may be on a projector.

### Things that happen

| | |
|---|---|
| A phone loses Wi-Fi or its battery dies | Answers already given are safe. The same phone picks up where it was. |
| Someone needs to change phones | They join again with the same name. You get a message asking whether to let them in. |
| Someone arrives late | They can still join, and have the time that is left. Open their row to give them more. |
| Someone finished by mistake | Open their row and let them continue. |
| You ended too early | Choose **Reopen**. Nothing is lost. |
| Your computer restarts | Open AirQuiz and share again. A running exam continues. |

Results are only sent to phones when you release them.

## Live mode

Everyone sees the same question at the same time and you move the class along: show the question, close it, look at the answers together, go on. A leaderboard is there if you want one.

## Written answers

Written answers wait for you under **To mark** in the report. People see that part of their mark is still to come until you are done.

## Your data

Everything stays on your computer. **Settings** has **Download a backup** and **Restore a backup**. If you use the portable version, it is all in the `AirQuizData` folder next to the program.

To use the teacher page from another device, set a password in **Settings** first, then open the shared address followed by `/teacher` and sign in as `teacher`.

Coming from version 1? AirQuiz 2 does not change your old data. Import the files in the `exams` folder of your old `AirQuizData`.
