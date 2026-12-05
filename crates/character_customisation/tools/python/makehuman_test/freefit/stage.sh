#!/bin/zsh
# Stages the free-fit test viewer's page with a fresh build number and the fit set its "New free fit" button opens.
SP=${0:A:h}
sed -e "s/{{build}}/$(date +%s)/g" -e "s/{{fitset}}/${1:-t1}/g" $SP/src/index.html > $SP/served/viewer2/index.html
