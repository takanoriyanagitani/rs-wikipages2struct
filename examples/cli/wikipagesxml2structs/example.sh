#!/bin/sh

bzfile=~/Downloads/enwiki-20250801-pages-articles-multistream.xml.bz2
offset=569
size=$(( 704588 - $offset ))
toffset=$(( 1 + $offset ))

tail --bytes=+$toffset "${bzfile}" |
	head --bytes="${size}" |
	bzcat |
	tail --lines=+1 |
	head -27 |
	sed \
		-n \
		-e '/^ *$/d' \
		-e /username/d \
		-e /comment/d \
		-e /parentid/d \
		-e /origin/d \
		-e /timestamp/d \
		-e /format/d \
		-e /model/d \
		-e /sha1/d \
		-e p |
	bat --language=xml

#exec echo

tail --bytes=+$toffset "${bzfile}" |
	head --bytes="${size}" |
	bzcat |
	./wikipagesxml2structs |
	sort |
	fgrep AccessibleComputing |
	head -1 |
	jq '{title, ns, id, redirect, revision}' |
	fgrep -v origin |
	dasel \
		--read=json \
		--write=yaml \
		--colour
