// @ts-nocheck

// When parameters do not fit on one line, each parameter goes on its own line.

function createUser (
  firstName: string,
  lastName: string,
  emailAddress: string,
  phoneNumber: string,
  homeAddress: string,
) {
  return { firstName, lastName, emailAddress, phoneNumber, homeAddress };
}
