//Exercise 1
let { name, years: age, isAdmin = false } = user;
//Exercise 2
let planetName = "Earth";
let currentUserName = "John";

//Exercise 3
let phrase = "Hello"

if (true) {
  let user = "John";
  function sayHi() {
    alert(`${phrase}, ${user}`)
  }
}

sayHi();
//Exercise 4
let user = {};
user.name = "John";
user.surname = "Smith";
user.name = "Pete";
delete user.name;
//Exercise 5
const user = { name: "John" };
user.name = "Pete"; // ✔ Works
//Exercise 6
let sum = 0;

for (let key in salaries) {
  sum += salaries[key];
}

//Exercise 7
result = (a + b < 4) ? "Below" : "Over";

//Exercise 8
let message =
  (login == "Employee") ? "Hello" :
  (login == "Director") ? "Greetings" :
  (login == "") ? "No login" :
  "";