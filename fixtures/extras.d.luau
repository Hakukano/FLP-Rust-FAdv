export type ExtraActor = {
	name: string,
	avatars: { [string]: string },
	portraits: { [string]: string },
}

export type Extras = {
	actors: { [string]: ExtraActor },
}

declare extras: Extras
