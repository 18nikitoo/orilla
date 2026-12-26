#!/bin/sh
# Hace stylesheet-dark.css y stylesheet-light.css en la carpeta indicada.
A="$(dirname "$0")/estilo.css"
pintar() { sed -e "s/@panelfirme/$1/g" -e "s/@panel/$2/g" -e "s/@texto/$3/g" -e "s/@suave/$4/g" -e "s/@tilefuerte/$5/g" -e "s/@tile/$6/g" -e "s/@borde/$7/g" -e "s/@apagado/$8/g" -e "s/@filo/$9/g" -e "s/@acento/#D97757/g" "$A"; }
pintar 'rgb(38,37,35)' 'rgba(30,29,27,0.95)' '#F4F3EE' '#C2BEB5' 'rgba(244,243,238,0.16)' 'rgba(244,243,238,0.08)' 'rgba(244,243,238,0.16)' 'rgba(244,243,238,0.32)' 'rgba(244,243,238,0.10)' > "$1/stylesheet-dark.css"
pintar 'rgb(255,255,253)' 'rgba(250,249,245,0.96)' '#141413' '#57554F' 'rgba(20,20,19,0.13)' 'rgba(20,20,19,0.07)' 'rgba(20,20,19,0.16)' 'rgba(20,20,19,0.30)' 'rgba(20,20,19,0.10)' > "$1/stylesheet-light.css"
cp "$1/stylesheet-dark.css" "$1/stylesheet.css"
