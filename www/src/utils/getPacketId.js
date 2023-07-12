const families = {
  Security: 1,
  System: 2,
  Login: 3,
  Account: 4,
  Play: 5,
  Character: 6,
  Move: 8,
  Direction: 9,
  Sit: 10,
  Emote: 11,
  Attack: 13,
  Magic: 14,
  Shop: 15,
  Item: 16,
  Skill: 18,
  Global: 19,
  Chat: 20,
  Map: 21,
  Channel: 22,
  Players: 25,
  Player: 26,
  Group: 27,
  Refresh: 28,
  Range: 30,
  NPCRange: 31,
  PlayerRange: 32,
  Paperdoll: 33,
  Effect: 34,
  Trade: 35,
  Chest: 36,
  Door: 37,
  Bank: 38,
  Locker: 39,
  Guild: 41,
  Sound: 42,
  Rest: 43,
  Gamebar: 44,
  Magic2: 45,
  Law: 49,
  Info: 50,
  Inn: 51,
  Quest: 52,
  Gather: 55,
  Charger: 56,
  Captcha: 249,
  Init: 255
};

const actions = {
  Request: 1,
  Confirm: 3,
  Result: 5,
  Delete: 6,
  Update: 7,
  New: 9,
  Add: 10,
  Set: 11,
  Get: 12,
  Do: 13,
  Buy: 14,
  Sell: 15,
  Open: 16,
  Close: 17,
  Play: 19,
  Hit: 20,
  List: 22,
  Private: 24,
  Public: 25,
  Drop: 28,
  Junk: 29,
  Give: 30,
  Pickup: 34,
  TargetSelf: 37,
  Talk: 41,
  Config: 230,
  Syn1: 231,
  Syn2: 232,
  Syn3: 233,
  Syn4: 234,
  Init: 255
};

export function getActionName({ action }) {
  return Object.keys(actions).find((key) => actions[key] === action);
}

export function getFamilyName({ family }) {
  return Object.keys(families).find((key) => families[key] === family);
}

export default function getPacketId({ action, family }) {
  const actionName = getActionName({ action });
  const familyName = getFamilyName({ family });
  return `${familyName}_${actionName}`;
}
