I want to create a game, but using TUI, the idea of the game is a 2D stick fight (sword) game.
There is menu like choosing characters with specific type of weapon.

### Weapon Sword Lists
1. Lightning type
  - Passive:
  * Can Summon Lightning in every 10 hits
  * The lightning may also cause paralysis
  * Can also have 5% critical chance
  * If the opponent uses water, it may able to strike back to its opponent.
  * If the opponent uses nature, it has the ability to chain the energy that may hit the opponent even in long range
  
  - Weakness:
  * Earth
  * Nature

  - Strength:
  * Fire
  * Water

  - Neutral:
  * Air

2. Fire Type
  - Passive:
  * Can give burn that last for 1.5s
  * The burn may also weaken the defense of the character
  * It can also have critical chance while in burn
  * While in burn, the health may decrease to 1% of the HP of character

  - Weakness:
  * Water
  * Earth

  - Strength:
  * Nature
  * Air

  - Neutral:
  * Lightning

3. Earth Type
  - Passive: 
  * It can cause earthquake
  * While in earthquake, an opponent may not move or stucked in place
  * If the opponent is water, it may cause mud that may able to freeze the opponent by 1.25s

  - Weakness:
  * Air
  * Nature
  * Fire

  - Strength:
  * Water
  
  - Neutral:
  * Lightning

4. Air Type
  - Passive:
  * It may attack in long range, but it is weaker than attacking in close range
  * In close range, it has sharp blade
  * If the opponent uses water type, it may able to freeze the opponent
  * If the opponent uses fire type, the fire may able to attack him and cause burn in long range

  - Weakness:
  * Nature
  * Fire
  
  - Strength:
  * Water
  * Earth

  - Neutral:
  * Lightning

5. Water Type
  - Passive:
  * It can cause tsanami that last for 3s
  * The tsunami may able to hit in maximum of 30% HP of the opponent
  * If the opponent uses lightning, it may able to hit him back.

  - Weakness:
  * Lightning
  * Earth
  * Nature

  - Strength:
  * Fire

  - Neutral:
  * Air

6. Nature Type
  - Passive:
  * It has a sharper blade in long range
  * If the opponent uses fire, the blade may weaken even in long range
  * I may able to give a higher defense for blocking the opponent's attack
  * If the opponent is earth, he is immune in earthquake's passive

  - Weakness:
  * Fire
  * Lightning

  - Strength:
  * Water
  * Earth
  
  - Neutral:
  * Air

### Strengths
Each strengths of the weapon (sword) may able to strengthen the defense of the weapon while blocking

### Weakness
Each weakness of the weapon (sword) may gain critical chances from its opponent by 25%

### Neutral
Just use the defaults for this.


### Character
Each character are all based on their weapon. Their color must be based on this.

* Fire - Red
* Water - Light Blue
* Nature - Green
* Earth - Brown
* Air - White
* Lightning - Light Purple

### Weapon characteristics
Each weapon may upgrade while in battle, but the weapon may also broken.
The weapon itself has life that is also based on the character, meaning,
if the user loses, the actual HP of the sword may able to decrease, and
once that it turns to zero, the sword will be broken. It may also heal once
it won the battle. If the user lost the battle, the HP of the sword may decrease by chance.
But if it won the battle, the HP of the sword will be increase by chance.

### Example of HP
If the HP is more than 15%, the decrease of sword will be at least 30% of the total HP
But if it is lower than that, it must be able to decrease by 3 to 5 HP.
Same with winning, the HP may able to gain health by at most 30% of the current HP.
Example his total HP 100 and it has 30 current HP, the health must be 30 + (30% of 30).
Also, it will gain HP.

### Weapon sizes
Each weapon may upgrade based on level, use each 5th level, like level 5, level 10 and so on.
The sword may able to get it longer, or wider.
If it is wider, the critical attack will increase.
If it is longer, the attack range increase.
Also, the side effect is, the sword become heavier, meaning the attack speed may lessen.

### Battlefield
Here are the lists of battle fields

* Lava - Fire
* Island - Earth
* Sea - Water
* Clouds - Air

Each of this field may help the swords to strengthen their passive, or may weaken it.
Use the weakness and strengths for additional reference

Example in lava, the passive for water won't work

### Battlefield passives
* Clouds
- any of them may die due to fall if they don't place in clouds, meaning, the platform are not solid and has spaces.

* Ground
- Solid ground, but it is surrounded by water. If the user touches water, it may hurt and drown

* Sea
- Solid ground, but they must always jump on it to float. It may drown them once they forgot to jump.

* Lava
- Something like swamp, but instead of water, it is lava. Basically there are places the they must not go to or else they will get burn.

If the user uses the sword based on the element, they are exempted, example they use water, and the battlefield is sea,
they don't need to jump always. They may able to float, as for the fire and lava, they won't able to get burn cause by the field.


### Controls
The controls must be case insensitve

W - Up
A - Left
S - Down
D - Right

J & K - Attack
U & I - Defense
